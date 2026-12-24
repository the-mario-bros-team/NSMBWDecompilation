//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9E320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9e320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9E330` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9e330() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9E340` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9e340() {
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80A9E350` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_80a9e350(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80A9E360` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80a9e360(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x148));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9E370` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9e370() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9E380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9e380() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A9E390` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a9e390(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A9E3C0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a9e3c0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E3F0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80a9e3f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80A9E470` (`d_enemiesNP`), 252 bytes.
pub unsafe fn create_80a9e470() -> u32 {
    let result = call1(0x8016_28C0, 0x880);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_2918u32));
        write_u32(result.wrapping_add(0x524) as usize, platform::rel(0x80B5_2B98u32));
        write_u32(result.wrapping_add(0x528) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x52C), platform::rel(0x80B5_2B98u32));
        write_u32(result.wrapping_add(0x548) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x54C));
        call5(0x802D_C9A0, result.wrapping_add(0x58C), 0x8016_9CD0, 0x8016_9D20, 0x40, 6);
        call1(0x8016_8D10, result.wrapping_add(0x70C));
        write_u32(result.wrapping_add(0x70C) as usize, platform::rel(0x80B3_30E0u32));
        call5(0x802D_C9A0, result.wrapping_add(0x768), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 6);
        call5(0x802D_C9A0, result.wrapping_add(0x7B0), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 6);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A9E570` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a9e570(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E6B0` (`d_enemiesNP`), 484 bytes.
pub unsafe fn step_through_80a9faf0_80a9e6b0(this: usize) -> u32 {
    call1(platform::rel(0x80A9_FAF0usize), this as u32);
    let field_8 = u32::from(read_u16(this + 8));
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    let chosen_4: f32;
    if field_8 == 0xA3 {
        let global = read_f32(platform::rel(0x80B2_F2E0usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_F298u32));
        write_u8(this + 0x1E7, 3);
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F268u32), 0, platform::rel(0x80B2_F280u32));
        let global_2 = read_f32(platform::rel(0x80B2_F2E4usize));
        let global_3 = read_f32(platform::rel(0x80B2_F24Cusize));
        let global_4 = read_f32(platform::rel(0x80B2_F248usize));
        let global_5 = read_f32(platform::rel(0x80B2_F254usize));
        let global_6 = read_f32(platform::rel(0x80B2_F250usize));
        write_u16(this + 0x872, 0);
        write_f32(this + 0x834, global_2);
        write_f32(this + 0x320, global_4);
        write_f32(this + 0x324, global_3);
        write_f32(this + 0x318, global_6);
        write_f32(this + 0x31C, global_5);
        chosen = global_5;
        chosen_2 = global_6;
        chosen_3 = global_3;
        chosen_4 = global_4;
    } else {
        call4(0x800B_86F0, (this + 0x484) as u32, 1, 0, 4);
        let global_7 = read_f32(platform::rel(0x80B2_F2E8usize));
        write_f32(this + 0xDC, global_7);
        write_f32(this + 0xE0, global_7);
        write_f32(this + 0xE4, global_7);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_F2BCu32));
        write_u8(this + 0x1E7, 3);
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F268u32), 0, platform::rel(0x80B2_F28Cu32));
        let global_8 = read_f32(platform::rel(0x80B2_F2ECusize));
        let global_9 = read_f32(platform::rel(0x80B2_F25Cusize));
        let global_10 = read_f32(platform::rel(0x80B2_F258usize));
        let global_11 = read_f32(platform::rel(0x80B2_F264usize));
        let global_12 = read_f32(platform::rel(0x80B2_F260usize));
        write_u16(this + 0x872, 1);
        write_f32(this + 0x834, global_8);
        write_f32(this + 0x320, global_10);
        write_f32(this + 0x324, global_9);
        write_f32(this + 0x318, global_12);
        write_f32(this + 0x31C, global_11);
        chosen = global_11;
        chosen_2 = global_12;
        chosen_3 = global_9;
        chosen_4 = global_10;
    }
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x238, field_ac);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, chosen, chosen_2, chosen_3, chosen_4);
    write_u8(this + 0x36D, 0);
    let result_8 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global_13 = read_f32(platform::rel(0x80B2_F2F4usize));
    let field_7f4d0dcc = read_u16(((result_8.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_F234u32))) as usize) as i16 as u32;
    let field_7f4d0dc0 = read_f32(((result_8.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x80B2_F240u32))) as usize);
    let global_14 = read_f32(platform::rel(0x80B2_F2F0usize));
    let global_15 = read_f32(platform::rel(0x80B2_F2F8usize));
    write_u8(this + 0x348, result_8 as u8);
    write_u16(this + 0x102, field_7f4d0dcc as u16);
    write_f32(this + 0x114, global_14);
    write_u16(this + 0x86C, 0);
    write_u16(this + 0x868, 0);
    write_f32(this + 0xE8, field_7f4d0dc0);
    write_f32(this + 0xEC, global_13);
    write_f32(this + 0xF0, global_13);
    write_f32(this + 0xF4, global_13);
    write_f32(this + 0xF8, global_15);
    write_f32(this + 0xFC, global_13);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_4648u32), field_7f4d0dcc, result_8.rotate_left(1) & 0x1FE, global_13, global_14, field_7f4d0dc0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A9EBB0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn return_1_80a9ebb0() -> u32 {
    1
}

/// Calls `0x80A9EBD0`.
///
/// # Original (untabled)
/// - Address: `0x80A9EBC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a9ebd0_80a9ebc0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A9_EBD0usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9EBD0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80a9ee00_80a9ebd0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_4844u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let result_3 = call1(platform::rel(0x80A9_EE00usize), this as u32);
        chosen = result_3;
    } else {
        let result_4 = call1(platform::rel(0x80A9_EC50usize), this as u32);
        chosen = result_4;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9EF20` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_virtual_80a9ef20(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 != 0x1BC {
        let field_1a4 = read_f32(this + 0x1A4);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u32(stack + 4, fctiwz(field_1a4));
        let local_c = read_u32(stack + 4);
        if field_348 == 1 {
            if (local_c as i32) > 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method_2 = read_u32(object_394 + 0x28) as usize;
                let result = call2(method_2, (this + 0x394) as u32, local_c);
                let vtable = read_u32(result as usize) as usize;
                let method_6 = read_u32(vtable + 0x14) as usize;
                let result_2 = call2(method_6, result, platform::rel(0x80B7_4648u32));
                let chosen_2: u32;
                if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60 + 0xD4) as usize;
                    let result_3 = call2(method_3, this as u32, platform::rel(0x80B7_4688u32));
                    chosen_2 = result_3;
                } else {
                    chosen_2 = result_2;
                }
                return chosen_2;
            }
        }
        let chosen_3: u32;
        if field_348 == 0 {
            let chosen_4: u32;
            if (local_c as i32) < 0 {
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_4 = read_u32(object_394_2 + 0x28) as usize;
                let result_4 = call2(method_4, (this + 0x394) as u32, local_c);
                let vtable_2 = read_u32(result_4 as usize) as usize;
                let method_5 = read_u32(vtable_2 + 0x14) as usize;
                let result_5 = call2(method_5, result_4, platform::rel(0x80B7_4648u32));
                let chosen_5: u32;
                if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method = read_u32(object_60_2 + 0xD4) as usize;
                    let result_6 = call2(method, this as u32, platform::rel(0x80B7_4688u32));
                    chosen_5 = result_6;
                } else {
                    chosen_5 = result_5;
                }
                chosen_4 = chosen_5;
            } else {
                chosen_4 = this as u32;
            }
            chosen_3 = chosen_4;
        } else {
            chosen_3 = this as u32;
        }
        chosen = chosen_3;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F210` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_800964a0_80a9f210(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_872 = u32::from(read_u16(this + 0x872));
    let chosen: u32;
    let chosen_2: u32;
    if field_872 == 1 {
        let result = call4(0x8009_64A0, this as u32, arg4, arg5, 0);
        if result != 0 {
            if result == 2 {
                let chosen_3: u32;
                if 0u32 & 0xFF != 0 {
                    let result_2 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
                    chosen_3 = result_2;
                } else {
                    chosen_3 = result;
                }
                return chosen_3;
            }
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method, (this + 0x394) as u32);
            let vtable = read_u32(result_3 as usize) as usize;
            let method_2 = read_u32(vtable + 0x14) as usize;
            let result_4 = call2(method_2, result_3, platform::rel(0x80B7_46C8u32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_4 = read_u32(object_394_2 + 0x28) as usize;
                let result_5 = call1(method_4, (this + 0x394) as u32);
                write_u32(this + 0x844, result_5);
                let object_60 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60 + 0xD4) as usize;
                call2(method_3, this as u32, platform::rel(0x80B7_46C8u32));
            } else {
                let global = read_f32(platform::rel(0x80B2_F2F4usize));
                let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
                method_call((this + 0x70C) as u32, global);
                write_u16(this + 0x874, 0);
            }
            let global_2 = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            let result_9 = call4(0x8019_7F00, global_2, 0x1D8, stack as u32, 0);
            let chosen_4: u32;
            if 0u32 & 0xFF != 0 {
                let result_10 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
                chosen_4 = result_10;
            } else {
                chosen_4 = result_9;
            }
            return chosen_4;
        }
        chosen = result;
        chosen_2 = 1;
    } else {
        let result_11 = call1(platform::rel(0x80A9_EFE0usize), this as u32);
        chosen = result_11;
        chosen_2 = result_11;
    }
    let chosen_5: u32;
    if chosen_2 & 0xFF != 0 {
        let result_12 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
        chosen_5 = result_12;
    } else {
        chosen_5 = chosen;
    }
    chosen_5
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F360` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_800964a0_80a9f360(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_872 = u32::from(read_u16(this + 0x872));
    let chosen: u32;
    let chosen_2: u32;
    if field_872 == 1 {
        let result = call4(0x8009_64A0, this as u32, arg4, arg5, 2);
        if result != 0 {
            if result == 2 {
                let chosen_3: u32;
                if 0u32 & 0xFF != 0 {
                    let result_2 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
                    chosen_3 = result_2;
                } else {
                    chosen_3 = result;
                }
                return chosen_3;
            }
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method, (this + 0x394) as u32);
            write_u32(this + 0x844, result_3);
            write_u8(this + 0x876, 0);
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0xD4) as usize;
            call2(method_2, this as u32, platform::rel(0x80B7_4708u32));
            write_u16(this + 0x868, 0);
            let global = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            let result_6 = call4(0x8019_7F00, global, 0x1D5, stack as u32, 0);
            let chosen_4: u32;
            if 0u32 & 0xFF != 0 {
                let result_7 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
                chosen_4 = result_7;
            } else {
                chosen_4 = result_6;
            }
            return chosen_4;
        }
        chosen = result;
        chosen_2 = 1;
    } else {
        let result_8 = call1(platform::rel(0x80A9_EFE0usize), this as u32);
        chosen = result_8;
        chosen_2 = result_8;
    }
    let chosen_5: u32;
    if chosen_2 & 0xFF != 0 {
        let result_9 = call2(platform::rel(0x80A9_F080usize), this as u32, arg5);
        chosen_5 = result_9;
    } else {
        chosen_5 = chosen;
    }
    chosen_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F630` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80a9f460_80a9f630(this: usize, arg4: u32, arg5: u32) -> u32 {
    call4(platform::rel(0x80A9_F460usize), this as u32, arg4, arg5, 0);
    write_u8(this + 0x876, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_4708u32));
    1
}

/// Calls `0x80A9F630`.
///
/// # Original (untabled)
/// - Address: `0x80A9F690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a9f630_80a9f690(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A9_F630usize), arg3);
    result
}

/// Calls `0x8009F840`.
///
/// # Original (untabled)
/// - Address: `0x80A9F6A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8009f840_80a9f6a0(arg3: u32) -> u32 {
    let result = call1(0x8009_F840, arg3);
    result
}

/// Calls `0x80A9F630`.
///
/// # Original (untabled)
/// - Address: `0x80A9F6B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a9f630_80a9f6b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A9_F630usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F6C0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80a9f460_80a9f6c0(this: usize, arg4: usize, arg5: usize, value1: f32) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let chosen: f32;
    if (object_4 as u32) != 0 {
        write_u8(this + 0x877, 0);
        let field_ac = read_f32(object_4_2 + 0xAC);
        let field_ac_2 = read_f32(object_4 + 0xAC);
        if field_ac < field_ac_2 {
            write_u8(this + 0x877, 1);
        }
        chosen = field_ac;
    } else {
        chosen = value1;
    }
    let method_call = platform::guest_fn!(platform::rel(0x80A9_F460usize), fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call(this as u32, arg4 as u32, arg5 as u32, 1, object_4_2 as u32, chosen);
    write_u8(this + 0x876, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_4708u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F7E0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80a9f750_80a9f7e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_872 = u32::from(read_u16(this + 0x872));
    let chosen: u32;
    if field_872 == 0 {
        call1(platform::rel(0x80A9_F750usize), this as u32);
        let global = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        let result_3 = call4(0x8019_7F00, global, 0x1D2, stack as u32, 0);
        chosen = result_3;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F850` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80a9f750_80a9f850(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_872 = u32::from(read_u16(this + 0x872));
    let chosen: u32;
    if field_872 == 0 {
        call1(platform::rel(0x80A9_F750usize), this as u32);
        let global = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        let result_3 = call4(0x8019_7F00, global, 0x1D2, stack as u32, 0);
        chosen = result_3;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9F8C0` (`d_enemiesNP`), 424 bytes.
pub unsafe fn step_through_800b8700_80a9f8c0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let field_872 = u32::from(read_u16(this + 0x872));
    let chosen: u32;
    if field_872 == 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_b4 = read_f32(this + 0xB4);
        let global = read_f32(platform::rel(0x80B2_F31Cusize));
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B2_F318usize));
        let field_ac = read_f32(this + 0xAC);
        let field_7f4d0cf8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F308u32))) as usize);
        let global_3 = read_f32(platform::rel(0x80B2_F320usize));
        let global_4 = read_f32(platform::rel(0x80B2_F324usize));
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global_2)));
        write_f32(stack + 0x18, fadds(f64::from(field_ac), f64::from(field_7f4d0cf8)));
        write_f32(stack + 0x20, field_b4);
        write_f32(stack + 0xC, global);
        write_f32(stack + 0x10, global_3);
        write_f32(stack + 0x14, global_4);
        chosen = 1;
    } else {
        let field_348_2 = u32::from(read_u8(this + 0x348));
        let global_5 = read_f32(platform::rel(0x80B2_F32Cusize));
        let field_b4_2 = read_f32(this + 0xB4);
        let field_b0_2 = read_f32(this + 0xB0);
        let global_6 = read_f32(platform::rel(0x80B2_F328usize));
        let field_ac_2 = read_f32(this + 0xAC);
        let field_7f4d0cf0 = read_f32(((field_348_2 << 2).wrapping_add(platform::rel(0x80B2_F310u32))) as usize);
        let global_7 = read_f32(platform::rel(0x80B2_F330usize));
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0_2), f64::from(global_6)));
        write_f32(stack + 0x18, fadds(f64::from(field_ac_2), f64::from(field_7f4d0cf0)));
        write_f32(stack + 0x20, field_b4_2);
        write_f32(stack + 0xC, global_5);
        write_f32(stack + 0x10, global_7);
        write_f32(stack + 0x14, global_5);
        chosen = 4;
    }
    write_u32(stack + 0x28, 0);
    let local_20 = read_f32(stack + 0x18);
    let local_1c = read_f32(stack + 0x14);
    write_u32(stack + 0x3C, 0);
    let local_18 = read_f32(stack + 0x10);
    write_u32(stack + 0x38, 0);
    let local_14 = read_f32(stack + 0xC);
    write_u32(stack + 0x34, 0);
    let local_28 = read_f32(stack + 0x20);
    write_u32(stack + 0x30, 0);
    let local_24 = read_f32(stack + 0x1C);
    write_u32(stack + 0x2C, 0);
    let global_8 = read_f32(platform::rel(0x80B2_F2F4usize));
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_u32(stack + 0x24, chosen);
    write_f32(stack + 0x28, local_20);
    write_f32(stack + 0x2C, local_24);
    write_f32(stack + 0x30, local_28);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, local_1c);
    write_f32(stack + 0x34, local_14);
    write_f32(stack + 0x38, local_18);
    write_f32(stack + 0x3C, local_1c);
    write_f32(stack + 0x40, global_8);
    write_f32(stack + 0x44, global_8);
    write_f32(stack + 0x48, global_8);
    write_f32(stack + 0x4C, global_8);
    write_f32(stack + 0x50, global_8);
    write_f32(stack + 0x54, global_8);
    write_f32(stack + 0x58, global_8);
    write_f32(stack + 0x5C, global_8);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, platform::rel(0x80B2_F228u32), chosen, local_28, local_24, local_20, local_14, local_18, local_1c);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9FA70` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80a9fd50_80a9fa70(this: usize) -> u32 {
    let field_84c = read_u32(this + 0x84C);
    write_u32(this + 0x858, 1);
    if field_84c.wrapping_sub(1) <= 1 {
        call2(platform::rel(0x80A9_FD50usize), this as u32, 0);
    }
    let global = read_f32(platform::rel(0x80B2_F334usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x70C) as u32, global);
    result_2
}

/// Writes fixed values, starting at `+0x858`.
///
/// # Original (untabled)
/// - Address: `0x80A9FAD0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_858_80a9fad0(this: usize) {
    write_u32(this + 0x858, 0);
    write_u32(this + 0x850, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA0520` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa0520() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AA06C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn copy_into_e8_80aa06c0(this: usize) {
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x80B2_F2F4usize));
    write_f32(this + 0xE8, global);
    write_u16(this + 0x102, (field_7fbd3e60 as i8 as u32) as u16);
    write_u8(this + 0x348, (object_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA06F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa06f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA0830` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa0830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA0960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa0960() {
}

/// Writes fixed values, starting at `+0x86A`.
///
/// # Original (untabled)
/// - Address: `0x80AA0A80` (`d_enemiesNP`), 36 bytes.
pub unsafe fn reset_86a_80aa0a80(this: usize) {
    let field_868 = u32::from(read_u16(this + 0x868));
    if field_868 != 0 {
        write_u16(this + 0x86A, 0xC0);
        return;
    }
    write_u16(this + 0x86A, 0x80);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA0AB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa0ab0() {
}

/// Writes fixed values, starting at `+0x878`.
///
/// # Original (untabled)
/// - Address: `0x80AA0B90` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_878_80aa0b90(this: usize) {
    write_u8(this + 0x878, 0);
    write_u16(this + 0x870, 0);
    write_u32(this + 0x854, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA1020` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa1020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA1080` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa1080() {
}

/// Calls `0x800A1B90`.
///
/// # Original (untabled)
/// - Address: `0x80AA1090` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b90_80aa1090(arg3: u32) -> u32 {
    let result = call1(0x800A_1B90, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA10A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa10a0() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AA12B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aa12b0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AA13B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80aa13b0() -> u32 {
    0
}

/// Calls `0x80096700`.
///
/// # Original (untabled)
/// - Address: `0x80AA13C0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_80096700_80aa13c0(this: usize) -> u32 {
    let field_872 = u32::from(read_u16(this + 0x872));
    if field_872 != 0 {
        return this as u32;
    }
    let result = call1(0x8009_6700, this as u32);
    result
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AA13E0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80aa13e0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA1410` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_802dca98_80aa1410(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x7B0), platform::rel(0x80A0_0200u32), 0xC, 6);
        call4(0x802D_CA98, arg3.wrapping_add(0x768), platform::rel(0x80A0_0200u32), 0xC, 6);
        if arg3.wrapping_add(0x70C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x70C), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x58C), 0x8016_9D20, 0x40, 6);
        call2(0x8016_9D20, arg3.wrapping_add(0x54C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA1CD0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80aa1db0_80aa1cd0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AA_1DB0usize), field_30);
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
/// - Address: `0x80AA1F20` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aa1f20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA2040` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_80aa2310_80aa2040(this: usize) -> u32 {
    call1(platform::rel(0x80AA_2310usize), this as u32);
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x5D0, (field_4 >> 8) & 0xF);
    write_u8(this + 0x348, ((field_4 >> 4) & 0xF) as u8);
    write_u32(this + 0x5CC, field_4 & 0xF);
    let chosen: f32;
    if field_4 & 0xF == 0 {
        let global = read_f32(platform::rel(0x80B2_F420usize));
        let global_2 = read_f32(platform::rel(0x80B2_F424usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        write_f32(this + 0x5C8, global_2);
        chosen = global;
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_F428usize));
        let global_4 = read_f32(platform::rel(0x80B2_F42Cusize));
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
        write_f32(this + 0x5C8, global_4);
        chosen = global_3;
    }
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F3FCu32), platform::rel(0x80B2_F408u32), platform::rel(0x80B2_F414u32), chosen);
    let field_5c8 = read_f32(this + 0x5C8);
    let global_5 = read_f32(platform::rel(0x80B2_F434usize));
    let global_6 = read_f32(platform::rel(0x80B2_F430usize));
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, -field_5c8);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_5);
    write_u8(this + 0x36D, 0);
    write_u8(this + 0x124, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_48C8u32), 0, global_6, -field_5c8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA2140` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80aa21e0_80aa2140(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80AA_21E0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AA2190` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_14_80aa2190(this: usize) -> u32 {
    let field_124 = u32::from(read_u8(this + 0x124));
    if field_124 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AA21D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aa21d0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA2430` (`d_enemiesNP`), 336 bytes.
pub unsafe fn step_through_800943d0_80aa2430(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_F438usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_d4 = read_f32(this + 0xD4);
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let global_2 = read_f32(platform::rel(0x80B2_F460usize));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_d4)));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(field_d0)));
    write_f32(stack + 8, global_2);
    let chosen: f32;
    if arg4 == 0 {
        let method_call = platform::guest_fn!(0x8009_43D0, fn(u32, f32, f32, f32) -> u32);
        method_call(stack as u32, fadds(f64::from(field_ac), f64::from(field_d0)), field_ac, fadds(f64::from(field_b0), f64::from(field_d4)));
        chosen = global;
    } else {
        let chosen_2: f32;
        if arg4 == 1 {
            let method_call = platform::guest_fn!(0x8009_43D0, fn(u32, f32, f32, f32) -> u32);
            method_call(stack as u32, fadds(f64::from(field_ac), f64::from(field_d0)), field_ac, fadds(f64::from(field_b0), f64::from(field_d4)));
            let global_3 = read_f32(platform::rel(0x80B2_F464usize));
            chosen_2 = global_3;
        } else {
            chosen_2 = global;
        }
        chosen = chosen_2;
    }
    let pointer = read_u32(0x8042_9F10) as usize;
    let field_154 = read_u32(pointer + 0x154);
    call3(0x800A_7C60, pointer as u32, field_154, (this + 0xAC) as u32);
    let global_4 = read_u32(platform::rel(0x80B2_F440usize));
    let global_5 = read_u32(platform::rel(0x80B2_F45Cusize));
    write_u32(stack + 0x10, global_4);
    let global_6 = read_u32(platform::rel(0x80B2_F450usize));
    let global_7 = read_u32(platform::rel(0x80B2_F454usize));
    let global_8 = read_u32(platform::rel(0x80B2_F458usize));
    write_u32(stack + 0x2C, global_5);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_9 = read_u32(platform::rel(0x80B2_F44Cusize));
    let global_10 = read_u32(platform::rel(0x80B2_F444usize));
    let global_11 = read_f32(0x8042_C2D8);
    let global_12 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x1C, global_9);
    let local_18 = read_f32(stack + 0x10);
    let local_35 = u32::from(read_u8(stack + 0x2D));
    write_u32(stack + 0x14, global_10);
    let global_13 = read_u32(platform::rel(0x80B2_F448usize));
    write_u32(stack + 0x18, global_13);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_18);
    write_f32(this + 0x418, chosen);
    write_f32(this + 0x41C, global_11);
    write_f32(this + 0x420, global_12);
    write_u32(this + 0x424, global_6);
    write_u32(this + 0x428, global_7);
    write_u32(this + 0x42C, global_8);
    write_u8(this + 0x430, field_348 as u8);
    write_u8(this + 0x431, local_35 as u8);
    write_f32(stack + 0x14, chosen);
    write_u32(stack + 0x20, global_6);
    write_u32(stack + 0x24, global_7);
    write_u32(stack + 0x28, global_8);
    write_f32(stack + 0x18, global_11);
    write_f32(stack + 0x1C, global_12);
    write_u8(stack + 0x2C, field_348 as u8);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2890` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA28A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa28a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA28B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa28b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA29A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa29a0() {
}

/// Writes fixed values, starting at `+0x5DE`.
///
/// # Original (untabled)
/// - Address: `0x80AA2A50` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_5de_80aa2a50(this: usize) {
    write_u8(this + 0x5DE, 0);
    write_u16(this + 0x500, 0x20);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2A70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2a70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2B20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2b20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2B30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2b30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2c90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA2CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa2ca0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA2D00` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80aa2d00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA2D90` (`d_enemiesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_80aa2d90() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_3188usize));
    let global_2 = read_u32(platform::rel(0x80B5_318Cusize));
    let global_3 = read_u32(platform::rel(0x80B5_3190usize));
    let global_4 = read_u32(platform::rel(0x80B5_3194usize));
    let global_5 = read_u32(platform::rel(0x80B5_3198usize));
    let global_6 = read_u32(platform::rel(0x80B5_319Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_31A0usize));
    let global_8 = read_u32(platform::rel(0x80B5_31A4usize));
    let global_9 = read_u32(platform::rel(0x80B5_31A8usize));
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
    method_call(platform::rel(0x80B7_4888u32), platform::rel(0x80B5_323Cu32), platform::rel(0x80B5_31A0u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_4888usize), platform::rel(0x80B5_32ECu32));
    write_u32(platform::rel(0x80B7_4894usize), local_b0);
    write_u32(platform::rel(0x80B7_4898usize), local_b4);
    write_u32(platform::rel(0x80B7_489Cusize), local_b8);
    write_u32(platform::rel(0x80B7_48A0usize), local_a4);
    write_u32(platform::rel(0x80B7_48A4usize), local_a8);
    write_u32(platform::rel(0x80B7_48A8usize), local_ac);
    write_u32(platform::rel(0x80B7_48ACusize), local_98);
    write_u32(platform::rel(0x80B7_48B0usize), local_9c);
    write_u32(platform::rel(0x80B7_48B4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4888u32), platform::rel(0x80AA_3190u32), platform::rel(0x80B7_4878u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80B5_31ACusize));
    let global_11 = read_u32(platform::rel(0x80B5_31B0usize));
    let global_12 = read_u32(platform::rel(0x80B5_31B4usize));
    let global_13 = read_u32(platform::rel(0x80B5_31B8usize));
    let global_14 = read_u32(platform::rel(0x80B5_31BCusize));
    let global_15 = read_u32(platform::rel(0x80B5_31C0usize));
    let global_16 = read_u32(platform::rel(0x80B5_31C4usize));
    let global_17 = read_u32(platform::rel(0x80B5_31C8usize));
    let global_18 = read_u32(platform::rel(0x80B5_31CCusize));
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
    method_call(platform::rel(0x80B7_48C8u32), platform::rel(0x80B5_3260u32), platform::rel(0x80B5_31C4u32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_48C8usize), platform::rel(0x80B5_32ECu32));
    write_u32(platform::rel(0x80B7_48D4usize), local_8c);
    write_u32(platform::rel(0x80B7_48D8usize), local_90);
    write_u32(platform::rel(0x80B7_48DCusize), local_94);
    write_u32(platform::rel(0x80B7_48E0usize), local_80);
    write_u32(platform::rel(0x80B7_48E4usize), local_84);
    write_u32(platform::rel(0x80B7_48E8usize), local_88);
    write_u32(platform::rel(0x80B7_48ECusize), local_74);
    write_u32(platform::rel(0x80B7_48F0usize), local_78);
    write_u32(platform::rel(0x80B7_48F4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_48C8u32), platform::rel(0x80AA_3190u32), platform::rel(0x80B7_48B8u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80B5_31D0usize));
    let global_20 = read_u32(platform::rel(0x80B5_31D4usize));
    let global_21 = read_u32(platform::rel(0x80B5_31D8usize));
    let global_22 = read_u32(platform::rel(0x80B5_31DCusize));
    let global_23 = read_u32(platform::rel(0x80B5_31E0usize));
    let global_24 = read_u32(platform::rel(0x80B5_31E4usize));
    let global_25 = read_u32(platform::rel(0x80B5_31E8usize));
    let global_26 = read_u32(platform::rel(0x80B5_31ECusize));
    let global_27 = read_u32(platform::rel(0x80B5_31F0usize));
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
    method_call(platform::rel(0x80B7_4908u32), platform::rel(0x80B5_3280u32), platform::rel(0x80B5_31E8u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_4908usize), platform::rel(0x80B5_32ECu32));
    write_u32(platform::rel(0x80B7_4914usize), local_68);
    write_u32(platform::rel(0x80B7_4918usize), local_6c);
    write_u32(platform::rel(0x80B7_491Cusize), local_70);
    write_u32(platform::rel(0x80B7_4920usize), local_5c);
    write_u32(platform::rel(0x80B7_4924usize), local_60);
    write_u32(platform::rel(0x80B7_4928usize), local_64);
    write_u32(platform::rel(0x80B7_492Cusize), local_50);
    write_u32(platform::rel(0x80B7_4930usize), local_54);
    write_u32(platform::rel(0x80B7_4934usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4908u32), platform::rel(0x80AA_3190u32), platform::rel(0x80B7_48F8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80B5_31F4usize));
    let global_29 = read_u32(platform::rel(0x80B5_31F8usize));
    let global_30 = read_u32(platform::rel(0x80B5_31FCusize));
    let global_31 = read_u32(platform::rel(0x80B5_3200usize));
    let global_32 = read_u32(platform::rel(0x80B5_3204usize));
    let global_33 = read_u32(platform::rel(0x80B5_3208usize));
    let global_34 = read_u32(platform::rel(0x80B5_320Cusize));
    let global_35 = read_u32(platform::rel(0x80B5_3210usize));
    let global_36 = read_u32(platform::rel(0x80B5_3214usize));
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
    method_call(platform::rel(0x80B7_4948u32), platform::rel(0x80B5_32A8u32), platform::rel(0x80B5_320Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4948usize), platform::rel(0x80B5_32ECu32));
    write_u32(platform::rel(0x80B7_4954usize), local_44);
    write_u32(platform::rel(0x80B7_4958usize), local_48);
    write_u32(platform::rel(0x80B7_495Cusize), local_4c);
    write_u32(platform::rel(0x80B7_4960usize), local_38);
    write_u32(platform::rel(0x80B7_4964usize), local_3c);
    write_u32(platform::rel(0x80B7_4968usize), local_40);
    write_u32(platform::rel(0x80B7_496Cusize), local_2c);
    write_u32(platform::rel(0x80B7_4970usize), local_30);
    write_u32(platform::rel(0x80B7_4974usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4948u32), platform::rel(0x80AA_3190u32), platform::rel(0x80B7_4938u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80B5_3218usize));
    let global_38 = read_u32(platform::rel(0x80B5_321Cusize));
    let global_39 = read_u32(platform::rel(0x80B5_3220usize));
    let global_40 = read_u32(platform::rel(0x80B5_3224usize));
    let global_41 = read_u32(platform::rel(0x80B5_3228usize));
    let global_42 = read_u32(platform::rel(0x80B5_322Cusize));
    let global_43 = read_u32(platform::rel(0x80B5_3230usize));
    let global_44 = read_u32(platform::rel(0x80B5_3234usize));
    let global_45 = read_u32(platform::rel(0x80B5_3238usize));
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
    method_call(platform::rel(0x80B7_4988u32), platform::rel(0x80B5_32C8u32), platform::rel(0x80B5_3230u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4988usize), platform::rel(0x80B5_32ECu32));
    write_u32(platform::rel(0x80B7_4994usize), local_20);
    write_u32(platform::rel(0x80B7_4998usize), local_24);
    write_u32(platform::rel(0x80B7_499Cusize), local_28);
    write_u32(platform::rel(0x80B7_49A0usize), local_14);
    write_u32(platform::rel(0x80B7_49A4usize), local_18);
    write_u32(platform::rel(0x80B7_49A8usize), local_1c);
    write_u32(platform::rel(0x80B7_49ACusize), global_37);
    write_u32(platform::rel(0x80B7_49B0usize), local_c);
    write_u32(platform::rel(0x80B7_49B4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B7_4988u32), platform::rel(0x80AA_3190u32), platform::rel(0x80B7_4978u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA31F0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aa31f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AA3280` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aa3280(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA3BF0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_800b8700_80aa3bf0(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_F550usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x80B7_49C0usize));
    write_u32(stack + 0x10, 0);
    let global_3 = read_f32(platform::rel(0x80B7_49BCusize));
    write_u32(stack + 0x14, 0);
    let global_4 = read_f32(platform::rel(0x80B7_49B8usize));
    write_u32(stack + 0x18, 0);
    let global_5 = read_f32(platform::rel(0x80B2_F52Cusize));
    write_u32(stack + 0x1C, 0);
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
    write_f32(stack, field_ac);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(stack + 8, field_b4);
    write_u32(stack + 0xC, 0);
    write_f32(stack + 0x10, field_ac);
    write_f32(stack + 0x14, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(stack + 0x18, field_b4);
    write_f32(stack + 0x1C, global_4);
    write_f32(stack + 0x20, global_3);
    write_f32(stack + 0x24, global_2);
    write_f32(stack + 0x28, global_5);
    write_f32(stack + 0x2C, global_5);
    write_f32(stack + 0x30, global_5);
    write_f32(stack + 0x34, global_5);
    write_f32(stack + 0x38, global_5);
    write_f32(stack + 0x3C, global_5);
    write_f32(stack + 0x40, global_5);
    write_f32(stack + 0x44, global_5);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0xC) as u32, 1, platform::rel(0x80B3_0000u32), platform::rel(0x80B7_49B8u32), fsubs(f64::from(field_b0), f64::from(global)), field_ac, field_b4, global_2, global_3, global_4);
    call4(0x802D_CA98, (stack + 0xC) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA3D00` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80168fe0_80aa3d00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_4AD0u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let global = read_f32(platform::rel(0x80B2_F52Cusize));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        let result_3 = method_call((this + 0x584) as u32, global);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA3D80` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_80aa3a10_80aa3d80(arg3: u32, arg4: u32) -> u32 {
    call1(platform::rel(0x80AA_3A10usize), arg3);
    let result_2 = call2(0x8009_7C40, arg3, arg4);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA3DD0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80aa3e30_80aa3dd0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x9C) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xA0) as usize;
    call1(method_2, this as u32);
    let result_3 = call1(platform::rel(0x80AA_3E30usize), this as u32);
    result_3
}

/// Calls `0x8008F9F0`.
///
/// # Original (untabled)
/// - Address: `0x80AA4230` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_8008f9f0_80aa4230(_arg3: u32, arg4: u32) -> u32 {
    let result = call5(0x8008_F9F0, platform::rel(0x80B5_3388u32), 0, arg4, 0, 0);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4250` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_80aa3340_80aa4250(this: usize) -> u32 {
    let field_4fc = read_u32(this + 0x4FC);
    write_u32(this + 0x4FC, field_4fc | 0x0001_0000);
    call1(platform::rel(0x80AA_3340usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_F530usize));
    let global_2 = read_f32(platform::rel(0x80B2_F52Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_F508u32), global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call1(platform::rel(0x80AA_3780usize), this as u32);
    let field_4fc_2 = read_u32(this + 0x4FC);
    let global_3 = read_f32(platform::rel(0x80B2_F52Cusize));
    write_u32(this + 0x4FC, field_4fc_2 | 2);
    write_f32(this + 0x114, global_3);
    write_u8(this + 0x36D, 4);
    call2(platform::rel(0x80AA_3E30usize), this as u32, field_4fc_2 | 2);
    1
}

/// Calls `0x80AA3A10`.
///
/// # Original (untabled)
/// - Address: `0x80AA45E0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80aa3a10_80aa45e0(arg3: u32) -> u32 {
    call1(platform::rel(0x80AA_3A10usize), arg3);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4610` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_800964a0_80aa4610(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_4B10u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_360 = read_u32(this + 0x360);
        if field_360 != 2 {
            let result_3 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
            let chosen_2: u32;
            if result_3 == 0 {
                let result_4 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
                chosen_2 = result_4;
            } else {
                if result_3 != 1 {
                    if result_3 != 3 {
                        return result_3;
                    }
                }
                let field_ec = read_f32(this + 0xEC);
                let field_e8 = read_f32(this + 0xE8);
                write_f32(stack, field_e8);
                write_f32(stack + 4, field_ec);
                let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
                let result_5 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8);
                chosen_2 = result_5;
            }
            return chosen_2;
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x3F0) as usize;
        let result_6 = call1(method_2, object_4 as u32);
        if result_6 != 0 {
            return result_6;
        }
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0x220) as usize;
        let result_7 = call2(method_4, this as u32, object_4 as u32);
        chosen = result_7;
    } else {
        let result_8 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        let chosen_3: u32;
        if result_8 == 0 {
            let result_9 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
            chosen_3 = result_9;
        } else {
            if result_8 != 1 {
                if result_8 != 3 {
                    return result_8;
                }
            }
            let field_ec_2 = read_f32(this + 0xEC);
            let field_e8_2 = read_f32(this + 0xE8);
            write_f32(stack, field_e8_2);
            write_f32(stack + 4, field_ec_2);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
            let result_10 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8_2);
            chosen_3 = result_10;
        }
        chosen = chosen_3;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4750` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_800964a0_80aa4750(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_4B10u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F0) as usize;
        let result_3 = call1(method_3, object_4 as u32);
        if result_3 != 0 {
            return result_3;
        }
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0x220) as usize;
        let result_4 = call2(method_4, this as u32, object_4 as u32);
        chosen = result_4;
    } else {
        let result_5 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        let chosen_2: u32;
        if result_5 == 0 {
            let result_6 = call3(0x8009_5C80, this as u32, arg4, arg5 as u32);
            chosen_2 = result_6;
        } else {
            let chosen_3: u32;
            if result_5 == 1 {
                let field_ec = read_f32(this + 0xEC);
                let field_e8 = read_f32(this + 0xE8);
                write_f32(stack, field_e8);
                write_f32(stack + 4, field_ec);
                let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
                let result_7 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8);
                chosen_3 = result_7;
            } else {
                chosen_3 = result_5;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4880` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_80aa3a10_80aa4880(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        call1(platform::rel(0x80AA_3A10usize), this as u32);
        let global = read_f32(platform::rel(0x80B2_F52Cusize));
        let global_2 = read_f32(platform::rel(0x80B2_F54Cusize));
        write_f32(this + 0x320, global);
        write_f32(this + 0x324, global);
        write_f32(this + 0x318, global_2);
        write_f32(this + 0x31C, global_2);
        let object_4 = read_u32(arg5 + 4) as usize;
        let field_e8 = read_f32(object_4 + 0xE8);
        if field_e8 >= global {
            write_u8(this + 0x480, 0);
        } else {
            write_u8(this + 0x480, 1);
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x6C) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
        let result_2 = method_call(object_4 as u32, global);
        let field_0 = u32::from(read_u8(result_2 as usize));
        write_u32(this + 0x4B4, field_0 as i8 as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        call2(method, this as u32, 0x8035_8004);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4950` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80aa3ec0_80aa4950(this: usize) -> u32 {
    write_u8(this + 0x38D, 0xFF);
    call1(platform::rel(0x80AA_3EC0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_2 = call2(method, this as u32, platform::rel(0x80B7_49D0u32));
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4B00` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8008c380_80aa4b00(this: usize) -> u32 {
    write_u8(this + 0x432, 0);
    call1(0x8008_C380, (this + 0x148) as u32);
    call1(platform::rel(0x80AA_3B70usize), this as u32);
    let field_391 = u32::from(read_u8(this + 0x391));
    let global = read_f32(platform::rel(0x80B2_F52Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_F564usize));
    let global_3 = read_f32(platform::rel(0x80B2_F560usize));
    let global_4 = read_f32(platform::rel(0x80B2_F568usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_3);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x11C, global);
    write_f32(this + 0x114, global_4);
    if field_391 == 1 {
        let global_5 = read_f32(platform::rel(0x80B2_F56Cusize));
        write_f32(this + 0xB4, global_5);
    } else {
        let global_6 = read_f32(platform::rel(0x80B2_F570usize));
        write_f32(this + 0xB4, global_6);
    }
    let method_call = platform::guest_fn!(platform::rel(0x80AA_3580usize), fn(u32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, global_3, global_2, global);
    result_3
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AA4BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aa4bb0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4BC0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_8006cde0_80aa4bc0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    let result_3 = call1(0x8009_55F0, this as u32);
    result_3
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4C10` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80aa4c10(this: usize) -> u32 {
    write_u8(this + 0x432, 0);
    call1(0x8008_C380, (this + 0x148) as u32);
    call1(platform::rel(0x80AA_3B70usize), this as u32);
    let field_428 = read_u32(this + 0x428);
    let global = read_f32(platform::rel(0x80B2_F52Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_F564usize));
    let global_3 = read_f32(platform::rel(0x80B2_F560usize));
    let global_4 = read_f32(platform::rel(0x80B2_F568usize));
    let field_431 = u32::from(read_u8(this + 0x431));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_3);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x11C, global);
    write_f32(this + 0x114, global_4);
    if (field_428 as i32) >= 0 {
        if (field_431 as i8 as u32) <= 3 {
            let global_5 = read_f32(0x8042_CC88);
            let global_6 = read_u32(0x8042_A050);
            let global_7 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call(global_6, this as u32, field_428, field_431 as i8 as u32, global_5, global_7, global_2);
        } else {
            if (field_431 as i8 as u32) == 0x32 {
                let global_8 = read_f32(platform::rel(0x80B2_F574usize));
                let global_9 = read_u32(0x8042_A050);
                let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
                method_call(global_9, this as u32, field_428, field_431 as i8 as u32, global, global_8, global_2);
            }
        }
    }
    let field_391 = u32::from(read_u8(this + 0x391));
    if field_391 == 1 {
        let global_10 = read_f32(platform::rel(0x80B2_F56Cusize));
        write_f32(this + 0xB4, global_10);
    } else {
        let global_11 = read_f32(platform::rel(0x80B2_F570usize));
        write_f32(this + 0xB4, global_11);
    }
    let result_5 = call1(platform::rel(0x80AA_3580usize), this as u32);
    result_5
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AA4D20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aa4d20(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA4D30` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_8006cde0_80aa4d30(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    let result_3 = call1(0x8009_55F0, this as u32);
    result_3
}

/// Calls the virtual method in slot `+0x178`.
///
/// # Original (untabled)
/// - Address: `0x80AA4D80` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_178_80aa4d80(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x178) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls `0x800A1920`.
///
/// # Original (untabled)
/// - Address: `0x80AA4D90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1920_80aa4d90(arg3: u32) -> u32 {
    let result = call1(0x800A_1920, arg3);
    result
}

/// Calls the virtual method in slot `+0x17C`.
///
/// # Original (untabled)
/// - Address: `0x80AA4DA0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_17c_80aa4da0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x17C) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA4EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa4ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA50D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa50d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA51C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa51c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA52B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa52b0() {
}

/// Calls `0x80AA34E0`.
///
/// # Original (untabled)
/// - Address: `0x80AA5360` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80aa34e0_80aa5360(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_F4D0usize));
    let global_2 = read_f32(platform::rel(0x80B2_F4CCusize));
    let method_call = platform::guest_fn!(platform::rel(0x80AA_34E0usize), fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call(arg3, 3, 1, global, global_2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA5380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa5380() {
}

/// Writes fixed values, starting at `+0xA55`.
///
/// # Original (untabled)
/// - Address: `0x80AA54B0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_a55_80aa54b0(this: usize) {
    write_u8(this + 0xA55, 0x40);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA54D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa54d0() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA5690` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_8016d4b0_80aa5690(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x924) as u32) != 0 {
            write_u32(this + 0x924, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x924) as u32, 0x8032_9958);
            if ((this + 0x924) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x924) as u32, 0);
            }
        }
        call4(0x802D_CA98, (this + 0x814) as u32, platform::rel(0x80A0_0240u32), 8, 0x20);
        call4(0x802D_CA98, (this + 0x614) as u32, platform::rel(0x80A0_0240u32), 8, 0x40);
        call2(0x8016_5E70, (this + 0x5E8) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x5BC) as u32, 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA5FC0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80aa60a0_80aa5fc0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AA_60A0usize), field_30);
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
/// - Address: `0x80AA6210` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aa6210(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA6E30` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80aa6e30(this: usize) -> u32 {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA6F30` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_800a7d80_80aa6f30(this: usize, arg4: u32, arg5: u32) -> u32 {
    let field_9f4 = read_u32(this + 0x9F4);
    let chosen: u32;
    if field_9f4 == 1 {
        let pointer = read_u32(0x8042_9F10) as usize;
        let field_148 = u32::from(read_u16(pointer + 0x148));
        write_u16(pointer + 0x148, field_148.wrapping_sub(1) as u16);
        chosen = pointer as u32;
    } else {
        chosen = arg5;
    }
    let field_9dc = read_u32(this + 0x9DC);
    if field_9dc == 1 {
        let field_9c8 = read_u32(this + 0x9C8);
        if field_9c8 != 0xFFFF_FFFF {
            let global = read_u32(0x8042_9F10);
            call3(0x800A_7D80, global, field_9c8, chosen);
        }
    }
    let field_a0c = u32::from(read_u16(this + 0xA0C));
    if field_a0c != 0 {
        call1(0x800D_AED0, (this + 0x868) as u32);
        call1(0x8008_C380, (this + 0x8C4) as u32);
    }
    1
}

/// Runs 35 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA70D0` (`d_enemiesNP`), 548 bytes.
pub unsafe fn step_through_800964a0_80aa70d0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_8 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_8, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_10 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_10, result, platform::rel(0x80B7_4C10u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_9 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_9, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_11 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_11, result_3, platform::rel(0x80B7_4C50u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_14 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_14, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_12 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_12, result_5, platform::rel(0x80B7_4C90u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let object_394_4 = read_u32(this + 0x394) as usize;
                let method_15 = read_u32(object_394_4 + 0x28) as usize;
                let result_7 = call1(method_15, (this + 0x394) as u32);
                let vtable_4 = read_u32(result_7 as usize) as usize;
                let method_17 = read_u32(vtable_4 + 0x14) as usize;
                let result_8 = call2(method_17, result_7, platform::rel(0x80B7_4CD0u32));
                if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                    return result_8;
                }
            }
        }
    }
    let field_9f4 = read_u32(this + 0x9F4);
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if field_9f4 == 1 {
        let field_38c = u32::from(read_u8(object_4 + 0x38C));
        if field_38c != 1 {
            if arg4 == (this + 0x148) as u32 {
                let result_9 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
                if result_9 == 0 {
                    let object_60 = read_u32(object_4 + 0x60) as usize;
                    let method_4 = read_u32(object_60 + 0x3F4) as usize;
                    let result_10 = call3(method_4, object_4 as u32, this as u32, 0);
                    let chosen_2: u32;
                    if result_10 != 0 {
                        let field_9f4_2 = read_u32(this + 0x9F4);
                        let chosen_3: u32;
                        if field_9f4_2 == 0 {
                            write_u16(this + 0xA0A, 0x18);
                            let result_11 = call1(0x800D_AED0, (this + 0x868) as u32);
                            chosen_3 = result_11;
                        } else {
                            chosen_3 = result_10;
                        }
                        chosen_2 = chosen_3;
                    } else {
                        chosen_2 = result_10;
                    }
                    return chosen_2;
                }
                if result_9 == 2 {
                    return result_9;
                }
                let field_4 = read_u32(arg5 + 4);
                let result_12 = call2(platform::rel(0x80AA_7C50usize), this as u32, field_4);
                return result_12;
            }
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0x3F4) as usize;
            let result_13 = call3(method_5, object_4 as u32, this as u32, 0);
            let chosen_4: u32;
            if result_13 != 0 {
                let field_9f4_3 = read_u32(this + 0x9F4);
                let chosen_5: u32;
                if field_9f4_3 == 0 {
                    write_u16(this + 0xA0A, 0x18);
                    let result_14 = call1(0x800D_AED0, (this + 0x868) as u32);
                    chosen_5 = result_14;
                } else {
                    chosen_5 = result_13;
                }
                chosen_4 = chosen_5;
            } else {
                chosen_4 = result_13;
            }
            return chosen_4;
        }
        let result_15 = call1(0x8005_6BD0, object_4 as u32);
        if result_15 == 0 {
            if arg4 == (this + 0x148) as u32 {
                let result_16 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
                if result_16 == 0 {
                    let object_60_3 = read_u32(object_4 + 0x60) as usize;
                    let method_6 = read_u32(object_60_3 + 0x3F4) as usize;
                    let result_17 = call3(method_6, object_4 as u32, this as u32, 0);
                    let chosen_6: u32;
                    if result_17 != 0 {
                        let field_9f4_4 = read_u32(this + 0x9F4);
                        let chosen_7: u32;
                        if field_9f4_4 == 0 {
                            write_u16(this + 0xA0A, 0x18);
                            let result_18 = call1(0x800D_AED0, (this + 0x868) as u32);
                            chosen_7 = result_18;
                        } else {
                            chosen_7 = result_17;
                        }
                        chosen_6 = chosen_7;
                    } else {
                        chosen_6 = result_17;
                    }
                    return chosen_6;
                }
                if result_16 == 2 {
                    return result_16;
                }
                let field_4_2 = read_u32(arg5 + 4);
                let result_19 = call2(platform::rel(0x80AA_7C50usize), this as u32, field_4_2);
                return result_19;
            }
            let object_60_4 = read_u32(object_4 + 0x60) as usize;
            let method_7 = read_u32(object_60_4 + 0x3F4) as usize;
            let result_20 = call3(method_7, object_4 as u32, this as u32, 0);
            let chosen_8: u32;
            if result_20 != 0 {
                let field_9f4_5 = read_u32(this + 0x9F4);
                let chosen_9: u32;
                if field_9f4_5 == 0 {
                    write_u16(this + 0xA0A, 0x18);
                    let result_21 = call1(0x800D_AED0, (this + 0x868) as u32);
                    chosen_9 = result_21;
                } else {
                    chosen_9 = result_20;
                }
                chosen_8 = chosen_9;
            } else {
                chosen_8 = result_20;
            }
            return chosen_8;
        }
        let result_22 = call2(0x8005_6CF0, object_4 as u32, 0x37);
        if result_22 == 0 {
            if arg4 == (this + 0x148) as u32 {
                let result_23 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
                if result_23 == 0 {
                    let object_60_5 = read_u32(object_4 + 0x60) as usize;
                    let method_13 = read_u32(object_60_5 + 0x3F4) as usize;
                    let result_24 = call3(method_13, object_4 as u32, this as u32, 0);
                    let chosen_10: u32;
                    if result_24 != 0 {
                        let field_9f4_6 = read_u32(this + 0x9F4);
                        let chosen_11: u32;
                        if field_9f4_6 == 0 {
                            write_u16(this + 0xA0A, 0x18);
                            let result_25 = call1(0x800D_AED0, (this + 0x868) as u32);
                            chosen_11 = result_25;
                        } else {
                            chosen_11 = result_24;
                        }
                        chosen_10 = chosen_11;
                    } else {
                        chosen_10 = result_24;
                    }
                    return chosen_10;
                }
                if result_23 == 2 {
                    return result_23;
                }
                let field_4_3 = read_u32(arg5 + 4);
                let result_26 = call2(platform::rel(0x80AA_7C50usize), this as u32, field_4_3);
                return result_26;
            }
            let object_60_6 = read_u32(object_4 + 0x60) as usize;
            let method_16 = read_u32(object_60_6 + 0x3F4) as usize;
            let result_27 = call3(method_16, object_4 as u32, this as u32, 0);
            let chosen_12: u32;
            if result_27 != 0 {
                let field_9f4_7 = read_u32(this + 0x9F4);
                let chosen_13: u32;
                if field_9f4_7 == 0 {
                    write_u16(this + 0xA0A, 0x18);
                    let result_28 = call1(0x800D_AED0, (this + 0x868) as u32);
                    chosen_13 = result_28;
                } else {
                    chosen_13 = result_27;
                }
                chosen_12 = chosen_13;
            } else {
                chosen_12 = result_27;
            }
            return chosen_12;
        }
        let object_60_7 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_7 + 0x3F4) as usize;
        let result_29 = call3(method_3, object_4 as u32, this as u32, 0);
        chosen = result_29;
    } else {
        if arg4 == (this + 0x148) as u32 {
            let result_30 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
            if result_30 == 0 {
                let object_60_8 = read_u32(object_4 + 0x60) as usize;
                let method = read_u32(object_60_8 + 0x3F4) as usize;
                let result_31 = call3(method, object_4 as u32, this as u32, 0);
                let chosen_14: u32;
                if result_31 != 0 {
                    let field_9f4_8 = read_u32(this + 0x9F4);
                    let chosen_15: u32;
                    if field_9f4_8 == 0 {
                        write_u16(this + 0xA0A, 0x18);
                        let result_32 = call1(0x800D_AED0, (this + 0x868) as u32);
                        chosen_15 = result_32;
                    } else {
                        chosen_15 = result_31;
                    }
                    chosen_14 = chosen_15;
                } else {
                    chosen_14 = result_31;
                }
                return chosen_14;
            }
            if result_30 == 2 {
                return result_30;
            }
            let field_4_4 = read_u32(arg5 + 4);
            let result_33 = call2(platform::rel(0x80AA_7C50usize), this as u32, field_4_4);
            return result_33;
        }
        let object_60_9 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60_9 + 0x3F4) as usize;
        let result_34 = call3(method_2, object_4 as u32, this as u32, 0);
        let chosen_16: u32;
        if result_34 != 0 {
            let field_9f4_9 = read_u32(this + 0x9F4);
            let chosen_17: u32;
            if field_9f4_9 == 0 {
                write_u16(this + 0xA0A, 0x18);
                let result_35 = call1(0x800D_AED0, (this + 0x868) as u32);
                chosen_17 = result_35;
            } else {
                chosen_17 = result_34;
            }
            chosen_16 = chosen_17;
        } else {
            chosen_16 = result_34;
        }
        chosen = chosen_16;
    }
    chosen
}

/// Calls `0x80AA70D0`.
///
/// # Original (untabled)
/// - Address: `0x80AA72F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80aa70d0_80aa72f0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AA_70D0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x400`.
///
/// # Original (untabled)
/// - Address: `0x80AA7500` (`d_enemiesNP`), 112 bytes.
pub unsafe fn call_slot_400_80aa7500(_arg3: u32, arg4: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_F6F4usize));
    let global_2 = read_f32(0x8042_A310);
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let global_3 = read_f32(platform::rel(0x80B2_F6F8usize));
    let method = read_u32(object_60 + 0x400) as usize;
    let field_10c = read_f32(arg4 + 0x10C);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(arg4 as u32, 1, 0, 2, (f64::from(fadds(f64::from(global), f64::from(global_2))) * f64::from(global_3)) as f32, field_10c);
    let pointer = read_u32(0x8042_9F10) as usize;
    write_u32(pointer + 0x138, 1);
    pointer as u32
}

/// Calls `0x80096910`.
///
/// # Original (untabled)
/// - Address: `0x80AA7600` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80096910_80aa7600(arg3: u32) -> u32 {
    let result = call1(0x8009_6910, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7610` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8006ced0_80aa7610(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_9f4 = read_u32(this + 0x9F4);
    let chosen: u32;
    if field_9f4 == 0 {
        call2(0x8006_CED0, (stack + 0xC) as u32, this as u32);
        let global = read_f32(platform::rel(0x80B2_F6FCusize));
        write_f32(stack, global);
        write_f32(stack + 4, global);
        write_f32(stack + 8, global);
        let result_2 = call5(0x8016_C890, platform::rel(0x80B5_3960u32), 0, (stack + 0xC) as u32, 0, stack as u32);
        chosen = result_2;
    } else {
        let result_3 = call1(0x8006_5660, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7790` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_80065970_80aa7790(this: usize, arg4: usize) -> u32 {
    call1(0x8006_5970, this as u32);
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method_2, arg4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    write_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
    let field_348 = u32::from(read_u8(arg4 + 0x348));
    write_u8(this + 0x348, field_348 as u8);
    let field_7f4d0a38 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F5C8u32))) as usize);
    let field_7f4d0a40 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B2_F5C0u32))) as usize) as i16 as u32;
    write_f32(this + 0xE8, field_7f4d0a38);
    write_f32(this + 0xF4, field_7f4d0a38);
    write_u16(this + 0x102, field_7f4d0a40 as u16);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0xA0) as usize;
    call5(method_3, this as u32, platform::rel(0x80B2_F5C0u32), platform::rel(0x80B2_F5C8u32), field_348 << 2, 0x10);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_3 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_4D8Cu32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7860` (`d_enemiesNP`), 404 bytes.
pub unsafe fn step_through_800b8700_80aa7860(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let field_9f4 = read_u32(this + 0x9F4);
    let chosen: u32;
    if field_9f4 == 1 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let global = read_f32(platform::rel(0x80B2_F714usize));
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B2_F710usize));
        let field_ac = read_f32(this + 0xAC);
        let field_7f4d08f8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F708u32))) as usize);
        let global_3 = read_f32(platform::rel(0x80B2_F718usize));
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global_2)));
        write_f32(stack + 0x18, fadds(f64::from(field_ac), f64::from(field_7f4d08f8)));
        write_f32(stack + 0x20, field_b4);
        write_f32(stack + 0xC, global);
        write_f32(stack + 0x10, global);
        write_f32(stack + 0x14, global_3);
        chosen = 2;
    } else {
        let field_b0_2 = read_f32(this + 0xB0);
        let global_4 = read_f32(platform::rel(0x80B2_F71Cusize));
        let field_b4_2 = read_f32(this + 0xB4);
        let field_ac_2 = read_f32(this + 0xAC);
        let global_5 = read_f32(platform::rel(0x80B2_F6A4usize));
        let global_6 = read_f32(platform::rel(0x80B2_F720usize));
        let global_7 = read_f32(platform::rel(0x80B2_F724usize));
        write_f32(stack + 0x18, field_ac_2);
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0_2), f64::from(global_4)));
        write_f32(stack + 0x20, field_b4_2);
        write_f32(stack + 0xC, global_5);
        write_f32(stack + 0x10, global_6);
        write_f32(stack + 0x14, global_7);
        chosen = 5;
    }
    write_u32(stack + 0x28, 0);
    let local_20 = read_f32(stack + 0x18);
    let local_1c = read_f32(stack + 0x14);
    write_u32(stack + 0x3C, 0);
    let local_18 = read_f32(stack + 0x10);
    write_u32(stack + 0x38, 0);
    let local_14 = read_f32(stack + 0xC);
    write_u32(stack + 0x34, 0);
    let local_28 = read_f32(stack + 0x20);
    write_u32(stack + 0x30, 0);
    let local_24 = read_f32(stack + 0x1C);
    write_u32(stack + 0x2C, 0);
    let global_8 = read_f32(platform::rel(0x80B2_F6A0usize));
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_u32(stack + 0x24, chosen);
    write_f32(stack + 0x28, local_20);
    write_f32(stack + 0x2C, local_24);
    write_f32(stack + 0x30, local_28);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, local_1c);
    write_f32(stack + 0x34, local_14);
    write_f32(stack + 0x38, local_18);
    write_f32(stack + 0x3C, local_1c);
    write_f32(stack + 0x40, global_8);
    write_f32(stack + 0x44, global_8);
    write_f32(stack + 0x48, global_8);
    write_f32(stack + 0x4C, global_8);
    write_f32(stack + 0x50, global_8);
    write_f32(stack + 0x54, global_8);
    write_f32(stack + 0x58, global_8);
    write_f32(stack + 0x5C, global_8);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, platform::rel(0x80B2_F590u32), chosen, local_28, local_24, local_20, local_14, local_18, local_1c);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7A00` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_80166ef0_80aa7a00(this: usize) -> u32 {
    let field_9f4 = read_u32(this + 0x9F4);
    let chosen: u32;
    if field_9f4 == 1 {
        let field_9ec = read_u32(this + 0x9EC);
        write_u16(this + 0x100, 0);
        write_u16(this + 0x104, 0);
        write_u32(this + 0x9D4, 0);
        let chosen_2: u32;
        if field_9ec == 1 {
            let global = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
            let result = method_call((this + 0x5C0) as u32, 0, global);
            chosen_2 = result;
        } else {
            chosen_2 = this as u32;
        }
        let field_9bc = read_u32(this + 0x9BC);
        if field_9bc == 0 {
            return chosen_2;
        }
        let field_348 = u32::from(read_u8(this + 0x348));
        let chosen_3: u32;
        if field_348 != 0 {
            let field_102 = read_u16(this + 0x102) as i16 as u32;
            if (field_102 as i32) <= 0 {
                write_u8(this + 0x348, field_348 as u8);
                let field_7f4d0a40 = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_F5C0u32))) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7f4d0a40 as u16);
                write_u32(this + 0x9BC, 0);
                return field_7f4d0a40;
            }
            chosen_3 = field_348 ^ 1;
        } else {
            let field_102_2 = read_u16(this + 0x102) as i16 as u32;
            let chosen_4: u32;
            if (field_102_2 as i32) < 0 {
                chosen_4 = field_348 ^ 1;
            } else {
                chosen_4 = field_348;
            }
            chosen_3 = chosen_4;
        }
        write_u8(this + 0x348, chosen_3 as u8);
        let field_7f4d0a40_2 = read_u16(((chosen_3.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_F5C0u32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4d0a40_2 as u16);
        write_u32(this + 0x9BC, 0);
        chosen = field_7f4d0a40_2;
    } else {
        let field_9ec_2 = read_u32(this + 0x9EC);
        let chosen_5: u32;
        if field_9ec_2 == 1 {
            let global_2 = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            let result_2 = method_call((this + 0x5EC) as u32, 0, global_2);
            chosen_5 = result_2;
        } else {
            chosen_5 = this as u32;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7AF0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_8008c380_80aa7af0(this: usize) -> u32 {
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    let field_a0c = u32::from(read_u16(this + 0xA0C));
    let chosen: u32;
    if field_a0c != 0 {
        call1(0x800D_AED0, (this + 0x868) as u32);
        let result_3 = call1(0x8008_C380, (this + 0x8C4) as u32);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA7B40` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_8008c330_80aa7b40(this: usize) -> u32 {
    let result = call1(0x8008_C330, (this + 0x148) as u32);
    let field_a0c = u32::from(read_u16(this + 0xA0C));
    let chosen: u32;
    if field_a0c != 0 {
        call1(0x800D_AE80, (this + 0x868) as u32);
        let result_3 = call1(0x8008_C330, (this + 0x8C4) as u32);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA8080` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_8008c380_80aa8080(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    call1(0x800D_AED0, arg3.wrapping_add(0x868));
    call1(0x8008_C380, arg3.wrapping_add(0x8C4));
    let result_4 = call3(0x8009_FFD0, arg3, arg4, arg5);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA80F0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8008c380_80aa80f0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    call1(0x800D_AED0, arg3.wrapping_add(0x868));
    call1(0x8008_C380, arg3.wrapping_add(0x8C4));
    let result_4 = call3(0x800A_0150, arg3, arg4, arg5);
    result_4
}

/// Calls `0x80AA80F0`.
///
/// # Original (untabled)
/// - Address: `0x80AA8160` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80aa80f0_80aa8160(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AA_80F0usize), arg3);
    result
}

/// Stores 5 fields, starting at `+0x988`.
///
/// # Original (untabled)
/// - Address: `0x80AA9730` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_988_80aa9730(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x988, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x98C, field_b0);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0x990, field_b4);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_38 = read_f32(pointer + 0x38);
    write_f32(this + 0x988, fsubs(f64::from(field_ac_2), f64::from(field_38)));
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_3c = read_f32(pointer_2 + 0x3C);
    write_f32(this + 0x98C, fsubs(f64::from(field_3c), f64::from(field_b0_2)));
    field_3c
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA9780` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa9780() {
}

/// Calls `0x80AA8C10`.
///
/// # Original (untabled)
/// - Address: `0x80AA98A0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn call_80aa8c10_80aa98a0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x988, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x98C, field_b0);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0x990, field_b4);
    write_u16(this + 0xA0A, 5);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_38 = read_f32(pointer + 0x38);
    write_f32(this + 0x988, fsubs(f64::from(field_ac_2), f64::from(field_38)));
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_3c = read_f32(pointer_2 + 0x3C);
    write_f32(this + 0x98C, fsubs(f64::from(field_3c), f64::from(field_b0_2)));
    let method_call = platform::guest_fn!(platform::rel(0x80AA_8C10usize), fn(u32, u32, f32, f32) -> u32);
    let result = method_call(this as u32, pointer_2 as u32, field_3c, field_38);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA98F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa98f0() {
}

/// Calls `0x80AA8C10`.
///
/// # Original (untabled)
/// - Address: `0x80AA9AA0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_80aa8c10_80aa9aa0(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u16(this + 0xA02, 0x23);
    let field_7f4d0a38 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F5C8u32))) as usize);
    write_f32(this + 0xE8, field_7f4d0a38);
    write_f32(this + 0xF4, field_7f4d0a38);
    let result = call3(platform::rel(0x80AA_8C10usize), this as u32, platform::rel(0x80B2_F5C8u32), field_348);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA9AD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa9ad0() {
}

/// Stores 3 fields, starting at `+0xA02`.
///
/// # Original (untabled)
/// - Address: `0x80AA9C30` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_a02_80aa9c30(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u16(this + 0xA02, 0x10);
    let field_7f4d0a38 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F5C8u32))) as usize);
    write_f32(this + 0xE8, field_7f4d0a38);
    write_f32(this + 0xF4, field_7f4d0a38);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AA9C60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aa9c60() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AA9EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aa9ef0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Calls `0x800A1830`.
///
/// # Original (untabled)
/// - Address: `0x80AA9F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1830_80aa9f00(arg3: u32) -> u32 {
    let result = call1(0x800A_1830, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA9F10` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_800a16a0_80aa9f10(this: usize) -> u32 {
    let result = call1(0x800A_16A0, this as u32);
    let field_a0c = u32::from(read_u16(this + 0xA0C));
    let chosen: u32;
    if field_a0c != 0 {
        call1(0x800D_AED0, (this + 0x868) as u32);
        let result_3 = call1(0x8008_C380, (this + 0x8C4) as u32);
        chosen = result_3;
    } else {
        chosen = result;
    }
    let field_9f4 = read_u32(this + 0x9F4);
    let chosen_2: u32;
    if field_9f4 == 1 {
        let global = read_f32(platform::rel(0x80B2_F6A4usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        chosen_2 = platform::rel(0x80B3_0000u32);
    } else {
        chosen_2 = chosen;
    }
    let field_9ec = read_u32(this + 0x9EC);
    let chosen_3: u32;
    if field_9ec == 1 {
        let field_9f4_2 = read_u32(this + 0x9F4);
        let chosen_4: u32;
        if field_9f4_2 == 1 {
            let global_2 = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
            let result_4 = method_call((this + 0x5C0) as u32, 0, global_2);
            chosen_4 = result_4;
        } else {
            let global_3 = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            let result_5 = method_call((this + 0x5EC) as u32, 0, global_3);
            chosen_4 = result_5;
        }
        chosen_3 = chosen_4;
    } else {
        chosen_3 = chosen_2;
    }
    chosen_3
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AA9FC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aa9fc0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AA9FD0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_8006cde0_80aa9fd0(this: usize, _arg4: u32, arg5: u32) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(global) as u16);
        chosen = 0x8043_0000;
        chosen_2 = field_100;
    } else {
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_sub(global_2) as u16);
        chosen = global_2;
        chosen_2 = arg5;
    }
    call3(0x8006_CDE0, this as u32, chosen, chosen_2);
    call1(0x8009_55F0, this as u32);
    let result_3 = call1(platform::rel(0x80AA_9250usize), this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAA050` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aaa050() {
}

/// Calls `0x800A1B60`.
///
/// # Original (untabled)
/// - Address: `0x80AAA060` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b60_80aaa060(arg3: u32) -> u32 {
    let result = call1(0x800A_1B60, arg3);
    result
}

/// Calls `0x800A1B70`.
///
/// # Original (untabled)
/// - Address: `0x80AAA070` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b70_80aaa070(arg3: u32) -> u32 {
    let result = call1(0x800A_1B70, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAA080` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_800a1470_80aaa080(this: usize) -> u32 {
    let result = call1(0x800A_1470, this as u32);
    let field_9ec = read_u32(this + 0x9EC);
    let chosen: u32;
    if field_9ec == 1 {
        let field_9f4 = read_u32(this + 0x9F4);
        let chosen_2: u32;
        if field_9f4 == 1 {
            let global = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
            let result_2 = method_call((this + 0x5C0) as u32, 0, global);
            chosen_2 = result_2;
        } else {
            let global_2 = read_f32(platform::rel(0x80B2_F6A0usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            let result_3 = method_call((this + 0x5EC) as u32, 0, global_2);
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80AAA0F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80aaa0f0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAA100` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_8006cde0_80aaa100(this: usize) -> u32 {
    let field_9c4 = read_u32(this + 0x9C4);
    let chosen: u32;
    if field_9c4 == 1 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_459 = u32::from(read_u8(this + 0x459));
        if field_348 == field_459 {
            let field_100 = read_u16(this + 0x100) as i16 as u32;
            write_u16(this + 0x100, field_100.wrapping_add(0x300) as u16);
            call2(0x8006_CDE0, this as u32, field_100);
            call1(0x8009_55F0, this as u32);
            let result_3 = call1(platform::rel(0x80AA_9250usize), this as u32);
            return result_3;
        }
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_sub(0x300) as u16);
        chosen = field_100_2;
    } else {
        let field_100_3 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_3.wrapping_add(0x300) as u16);
        chosen = field_100_3;
    }
    call2(0x8006_CDE0, this as u32, chosen);
    call1(0x8009_55F0, this as u32);
    let result_6 = call1(platform::rel(0x80AA_9250usize), this as u32);
    result_6
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80AAA190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a16a0_80aaa190(arg3: u32) -> u32 {
    let result = call1(0x800A_16A0, arg3);
    result
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AAA1A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80aaa1a0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAA1B0` (`d_enemiesNP`), 240 bytes.
pub unsafe fn step_through_8006cde0_80aaa1b0(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d0798 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_F868u32))) as usize) as i16 as u32;
        chosen = global;
        chosen_2 = 0u32.wrapping_sub(field_7f4d0798) as i16 as u32;
    } else {
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d0798_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_F868u32))) as usize) as i16 as u32;
        chosen = 0u32.wrapping_sub(global_2) as i16 as u32;
        chosen_2 = field_7f4d0798_2;
    }
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen_3: u32;
    let chosen_4: f32;
    let chosen_5: f32;
    if field_45d != 0 {
        write_u32(stack + 4, chosen ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_F830usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_F830usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_4 = read_f32(0x8042_C1C4);
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_3)) * f64::from(global_4)) as f32));
        let local_14 = read_u32(stack + 0xC);
        chosen_3 = local_14;
        chosen_4 = fsubs(local_8, global_3);
        chosen_5 = global_3 as f32;
    } else {
        chosen_3 = chosen;
        chosen_4 = value1;
        chosen_5 = value2;
    }
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(chosen_3) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(chosen_2) as u16);
    let method_call = platform::guest_fn!(0x8006_CDE0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_100.wrapping_add(chosen_3), chosen_3, chosen_2, chosen_4, chosen_5);
    call1(0x8009_55F0, this as u32);
    let result_3 = call1(platform::rel(0x80AA_9250usize), this as u32);
    result_3
}

/// Calls `0x80AA98A0`.
///
/// # Original (untabled)
/// - Address: `0x80AAA2A0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_80aa98a0_80aaa2a0(this: usize) -> u32 {
    write_u32(this + 0x9B8, 5);
    let result = call1(platform::rel(0x80AA_98A0usize), this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAA2B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aaa2b0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAA2C0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80aa9900_80aaa2c0(this: usize) -> u32 {
    let field_9b8 = read_u32(this + 0x9B8);
    if field_9b8 != 0 {
        write_u32(this + 0x9B8, field_9b8.wrapping_sub(1));
    }
    let field_9b8_2 = read_u32(this + 0x9B8);
    if field_9b8_2 == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x9C) as usize;
        call2(method, this as u32, field_9b8);
    }
    let result_2 = call1(platform::rel(0x80AA_9900usize), this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAA4A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aaa4a0() {
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AAA4B0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80aaa4b0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAA4E0` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_8008c260_80aaa4e0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8008_C260, (this + 0x8C4) as u32, 0xFFFF_FFFF);
        if ((this + 0x868) as u32) != 0 {
            call2(0x800D_AE00, (this + 0x868) as u32, 0);
        }
        if ((this + 0x740) as u32) != 0 {
            write_u32(this + 0x740, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x740) as u32, 0x8032_9958);
            if ((this + 0x740) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x740) as u32, 0);
            }
        }
        if ((this + 0x618) as u32) != 0 {
            write_u32(this + 0x618, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x618) as u32, 0x8032_9958);
            if ((this + 0x618) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x618) as u32, 0);
            }
        }
        call2(0x8016_5E70, (this + 0x5EC) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x5C0) as u32, 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAAF30` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80aab010_80aaaf30(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AA_B010usize), field_30);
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
/// - Address: `0x80AAB180` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aab180(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AABD10` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_80aacfa0_80aabd10(this: usize) -> u32 {
    call1(platform::rel(0x80AA_CFA0usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_e18 = read_u32(this + 0xE18);
    if field_e18 == 0 {
        let global = read_f32(platform::rel(0x80B2_F894usize));
        let global_2 = read_f32(platform::rel(0x80B2_F8B4usize));
        if !(global == global_2) {
            let global_3 = read_f32(platform::rel(0x80B2_F8C4usize));
            let global_4 = read_f32(platform::rel(0x80B2_F8C0usize));
            write_f32(this + 0xDC, global_3);
            write_f32(this + 0xE0, global_3);
            write_f32(this + 0xE4, global_3);
            write_f32(this + 0xDF0, (f64::from(global_4) * f64::from(global_3)) as f32);
        } else {
            let global_5 = read_f32(platform::rel(0x80B2_F8BCusize));
            let global_6 = read_f32(platform::rel(0x80B2_F8C0usize));
            write_f32(this + 0xDC, global_5);
            write_f32(this + 0xE0, global_5);
            write_f32(this + 0xE4, global_5);
            write_f32(this + 0xDF0, (f64::from(global_6) * f64::from(global_5)) as f32);
        }
    }
    call1(0x8007_FDA0, (this + 0xA60) as u32);
    let field_e3a = u32::from(read_u8(this + 0xE3A));
    if field_e3a == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    write_u8(this + 0xE39, 0);
    write_u8(this + 0xE40, 0xFF);
    write_u8(this + 0xE41, 0xFF);
    write_u8(this + 0xE42, 0xFF);
    write_u8(this + 0xE43, 0xFF);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AABE00` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80aacc00_80aabe00(this: usize) -> u32 {
    let field_e18 = read_u32(this + 0xE18);
    if field_e18 == 0 {
        call1(platform::rel(0x80AA_CC00usize), this as u32);
    } else {
        if field_e18 == 2 {
            call1(platform::rel(0x80AA_C610usize), this as u32);
        } else {
            let field_e3a = u32::from(read_u8(this + 0xE3A));
            if field_e3a != 0 {
                call1(platform::rel(0x80AA_C870usize), this as u32);
            } else {
                call1(platform::rel(0x80AA_C360usize), this as u32);
            }
        }
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80AABE60` (`d_enemiesNP`), 132 bytes.
pub unsafe fn forward_to_8007f950_80aabe60(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0xA60));
    1
}

/// Stores 2 fields, starting at `+0xE1C`.
///
/// # Original (untabled)
/// - Address: `0x80AABE90` (`d_enemiesNP`), 56 bytes.
pub unsafe fn copy_into_e1c_80aabe90(this: usize, arg4: usize) {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return;
        }
    }
    let global = u32::from(read_u8(0x8042_9CFA));
    if global & 8 != 0 {
        return;
    }
    let field_e0c = read_u32(this + 0xE0C);
    write_u32(this + 0xE1C, field_e0c);
    write_u32(this + 0xE30, 1);
}

/// Calls `0x80AABE90`.
///
/// # Original (untabled)
/// - Address: `0x80AABED0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80aabe90_80aabed0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AA_BE90usize), arg3);
    result
}

/// Calls `0x80AABE90`.
///
/// # Original (untabled)
/// - Address: `0x80AABEE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80aabe90_80aabee0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AA_BE90usize), arg3);
    result
}

/// Writes fixed values, starting at `+0xE1C`.
///
/// # Original (untabled)
/// - Address: `0x80AAD730` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_e1c_80aad730(this: usize) {
    let field_e18 = read_u32(this + 0xE18);
    if field_e18 == 0 {
        let field_e10 = read_u32(this + 0xE10);
        if field_e10 == 1 {
            write_u32(this + 0xE1C, 0);
            return;
        }
    }
    write_u32(this + 0xE1C, 0x30);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAD760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aad760() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAD830` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aad830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AADC40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aadc40() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AADED0` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_802dca98_80aaded0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xC90), platform::rel(0x80A0_0200u32), 0xC, 0x10);
        call4(0x802D_CA98, arg3.wrapping_add(0xBB8), platform::rel(0x80A0_0200u32), 0xC, 0x10);
        call2(0x8007_F810, arg3.wrapping_add(0xA60), 0xFFFF_FFFF);
        if arg3.wrapping_add(0xA0C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0xA0C), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x60C), 0x8016_9D20, 0x40, 0x10);
        call2(0x8016_9D20, arg3.wrapping_add(0x5CC), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x58C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AADFC0` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80aadfc0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_43B0usize));
    let global_2 = read_u32(platform::rel(0x80B5_43B4usize));
    let global_3 = read_u32(platform::rel(0x80B5_43B8usize));
    let global_4 = read_u32(platform::rel(0x80B5_43BCusize));
    let global_5 = read_u32(platform::rel(0x80B5_43C0usize));
    let global_6 = read_u32(platform::rel(0x80B5_43C4usize));
    let global_7 = read_u32(platform::rel(0x80B5_43C8usize));
    let global_8 = read_u32(platform::rel(0x80B5_43CCusize));
    let global_9 = read_u32(platform::rel(0x80B5_43D0usize));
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
    method_call(platform::rel(0x80B7_4E90u32), platform::rel(0x80B5_441Cu32), platform::rel(0x80B5_43C8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_4E90usize), platform::rel(0x80B5_4470u32));
    write_u32(platform::rel(0x80B7_4E9Cusize), local_68);
    write_u32(platform::rel(0x80B7_4EA0usize), local_6c);
    write_u32(platform::rel(0x80B7_4EA4usize), local_70);
    write_u32(platform::rel(0x80B7_4EA8usize), local_5c);
    write_u32(platform::rel(0x80B7_4EACusize), local_60);
    write_u32(platform::rel(0x80B7_4EB0usize), local_64);
    write_u32(platform::rel(0x80B7_4EB4usize), local_50);
    write_u32(platform::rel(0x80B7_4EB8usize), local_54);
    write_u32(platform::rel(0x80B7_4EBCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4E90u32), platform::rel(0x80AA_E240u32), platform::rel(0x80B7_4E80u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_43D4usize));
    let global_11 = read_u32(platform::rel(0x80B5_43D8usize));
    let global_12 = read_u32(platform::rel(0x80B5_43DCusize));
    let global_13 = read_u32(platform::rel(0x80B5_43E0usize));
    let global_14 = read_u32(platform::rel(0x80B5_43E4usize));
    let global_15 = read_u32(platform::rel(0x80B5_43E8usize));
    let global_16 = read_u32(platform::rel(0x80B5_43ECusize));
    let global_17 = read_u32(platform::rel(0x80B5_43F0usize));
    let global_18 = read_u32(platform::rel(0x80B5_43F4usize));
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
    method_call(platform::rel(0x80B7_4ED0u32), platform::rel(0x80B5_4438u32), platform::rel(0x80B5_43ECu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4ED0usize), platform::rel(0x80B5_4470u32));
    write_u32(platform::rel(0x80B7_4EDCusize), local_44);
    write_u32(platform::rel(0x80B7_4EE0usize), local_48);
    write_u32(platform::rel(0x80B7_4EE4usize), local_4c);
    write_u32(platform::rel(0x80B7_4EE8usize), local_38);
    write_u32(platform::rel(0x80B7_4EECusize), local_3c);
    write_u32(platform::rel(0x80B7_4EF0usize), local_40);
    write_u32(platform::rel(0x80B7_4EF4usize), local_2c);
    write_u32(platform::rel(0x80B7_4EF8usize), local_30);
    write_u32(platform::rel(0x80B7_4EFCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4ED0u32), platform::rel(0x80AA_E240u32), platform::rel(0x80B7_4EC0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_43F8usize));
    let global_20 = read_u32(platform::rel(0x80B5_43FCusize));
    let global_21 = read_u32(platform::rel(0x80B5_4400usize));
    let global_22 = read_u32(platform::rel(0x80B5_4404usize));
    let global_23 = read_u32(platform::rel(0x80B5_4408usize));
    let global_24 = read_u32(platform::rel(0x80B5_440Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_4410usize));
    let global_26 = read_u32(platform::rel(0x80B5_4414usize));
    let global_27 = read_u32(platform::rel(0x80B5_4418usize));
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
    method_call(platform::rel(0x80B7_4F10u32), platform::rel(0x80B5_4454u32), platform::rel(0x80B5_4410u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4F10usize), platform::rel(0x80B5_4470u32));
    write_u32(platform::rel(0x80B7_4F1Cusize), local_20);
    write_u32(platform::rel(0x80B7_4F20usize), local_24);
    write_u32(platform::rel(0x80B7_4F24usize), local_28);
    write_u32(platform::rel(0x80B7_4F28usize), local_14);
    write_u32(platform::rel(0x80B7_4F2Cusize), local_18);
    write_u32(platform::rel(0x80B7_4F30usize), local_1c);
    write_u32(platform::rel(0x80B7_4F34usize), global_19);
    write_u32(platform::rel(0x80B7_4F38usize), local_c);
    write_u32(platform::rel(0x80B7_4F3Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_4F10u32), platform::rel(0x80AA_E240u32), platform::rel(0x80B7_4F00u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAE2A0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aae2a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AAE330` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aae330(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AAE4E0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80aae4e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAE9B0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_80aaf320_80aae9b0(this: usize) -> u32 {
    call1(platform::rel(0x80AA_F320usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80AA_EB30usize), this as u32);
    call1(platform::rel(0x80AA_F1C0usize), this as u32);
    let field_8cc = read_f32(this + 0x8CC);
    let field_8d0 = read_f32(this + 0x8D0);
    let field_8d4 = read_f32(this + 0x8D4);
    let field_8d8 = read_f32(this + 0x8D8);
    let field_8dc = read_f32(this + 0x8DC);
    let field_8e0 = read_f32(this + 0x8E0);
    let field_8e4 = read_f32(this + 0x8E4);
    let field_8e8 = read_f32(this + 0x8E8);
    write_f32(this + 0x164, field_8cc);
    write_f32(this + 0x168, field_8d0);
    write_f32(this + 0x16C, field_8d4);
    write_f32(this + 0x170, field_8d8);
    write_f32(this + 0x6FC, field_8dc);
    write_f32(this + 0x700, field_8e0);
    write_f32(this + 0x704, field_8e4);
    write_f32(this + 0x708, field_8e8);
    let method_call = platform::guest_fn!(0x8006_4F50, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, 0, field_8e4, field_8e0, field_8dc, field_8d8, field_8d4, field_8d0, field_8cc);
    1
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AAEA90` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8008c380_80aaea90(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x6E0));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAEAC0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80aaeac0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80AAF170` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_8006ced0_80aaf170(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, stack as u32, arg3);
    let result_2 = call5(0x8016_C890, platform::rel(0x80B5_44F0u32), 0, stack as u32, 0, 0);
    result_2
}

/// Stores 2 fields, starting at `+0x1815`.
///
/// # Original (untabled)
/// - Address: `0x80AAF4D0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_1815_80aaf4d0(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x1815, 1);
    write_u16(this + 0x500, (((field_4 >> 4) & 0xF).wrapping_mul(0x3C)) as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAF4F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aaf4f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AAF6E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aaf6e0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AAF860` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aaf860() -> u32 {
    1
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80AAF870` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80aaf870(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AAF8A0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80aaf8a0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAF8D0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_802dca98_80aaf8d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call4(0x802D_CA98, (this + 0x90C) as u32, 0x8006_CFA0, 0xF0, 0xF);
        call2(0x8008_C260, (this + 0x828) as u32, 0xFFFF_FFFF);
        call2(0x8008_C260, (this + 0x784) as u32, 0xFFFF_FFFF);
        call2(0x8008_C260, (this + 0x6E0) as u32, 0xFFFF_FFFF);
        if ((this + 0x5B8) as u32) != 0 {
            write_u32(this + 0x5B8, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5B8) as u32, 0x8032_9958);
            if ((this + 0x5B8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5B8) as u32, 0);
            }
        }
        call2(0x8016_5E70, (this + 0x58C) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80AAF9D0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80aaf9d0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_47C8usize));
    let global_2 = read_u32(platform::rel(0x80B5_47CCusize));
    let global_3 = read_u32(platform::rel(0x80B5_47D0usize));
    let global_4 = read_u32(platform::rel(0x80B5_47D4usize));
    let global_5 = read_u32(platform::rel(0x80B5_47D8usize));
    let global_6 = read_u32(platform::rel(0x80B5_47DCusize));
    let global_7 = read_u32(platform::rel(0x80B5_47E0usize));
    let global_8 = read_u32(platform::rel(0x80B5_47E4usize));
    let global_9 = read_u32(platform::rel(0x80B5_47E8usize));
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
    method_call(platform::rel(0x80B7_4F50u32), platform::rel(0x80B5_4810u32), platform::rel(0x80B5_47E0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4F50usize), platform::rel(0x80B5_4850u32));
    write_u32(platform::rel(0x80B7_4F5Cusize), local_44);
    write_u32(platform::rel(0x80B7_4F60usize), local_48);
    write_u32(platform::rel(0x80B7_4F64usize), local_4c);
    write_u32(platform::rel(0x80B7_4F68usize), local_38);
    write_u32(platform::rel(0x80B7_4F6Cusize), local_3c);
    write_u32(platform::rel(0x80B7_4F70usize), local_40);
    write_u32(platform::rel(0x80B7_4F74usize), local_2c);
    write_u32(platform::rel(0x80B7_4F78usize), local_30);
    write_u32(platform::rel(0x80B7_4F7Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4F50u32), platform::rel(0x80AA_FB90u32), platform::rel(0x80B7_4F40u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B5_47ECusize));
    let global_11 = read_u32(platform::rel(0x80B5_47F0usize));
    let global_12 = read_u32(platform::rel(0x80B5_47F4usize));
    let global_13 = read_u32(platform::rel(0x80B5_47F8usize));
    let global_14 = read_u32(platform::rel(0x80B5_47FCusize));
    let global_15 = read_u32(platform::rel(0x80B5_4800usize));
    let global_16 = read_u32(platform::rel(0x80B5_4804usize));
    let global_17 = read_u32(platform::rel(0x80B5_4808usize));
    let global_18 = read_u32(platform::rel(0x80B5_480Cusize));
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
    method_call(platform::rel(0x80B7_4F90u32), platform::rel(0x80B5_4830u32), platform::rel(0x80B5_4804u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4F90usize), platform::rel(0x80B5_4850u32));
    write_u32(platform::rel(0x80B7_4F9Cusize), local_20);
    write_u32(platform::rel(0x80B7_4FA0usize), local_24);
    write_u32(platform::rel(0x80B7_4FA4usize), local_28);
    write_u32(platform::rel(0x80B7_4FA8usize), local_14);
    write_u32(platform::rel(0x80B7_4FACusize), local_18);
    write_u32(platform::rel(0x80B7_4FB0usize), local_1c);
    write_u32(platform::rel(0x80B7_4FB4usize), global_10);
    write_u32(platform::rel(0x80B7_4FB8usize), local_c);
    write_u32(platform::rel(0x80B7_4FBCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_4F90u32), platform::rel(0x80AA_FB90u32), platform::rel(0x80B7_4F80u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAFBF0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aafbf0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AAFC80` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aafc80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AAFE80` (`d_enemiesNP`), 412 bytes.
pub unsafe fn step_through_800df180_80aafe80(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B5_48B0u32), platform::rel(0x80B5_4894u32), global);
    write_u32(this + 0x540, result);
    let result_2 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B5_48B0u32));
    write_u32(stack + 0x20, result_2);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 0x20) as u32, (this + 0x524) as u32, 0x32C, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B5_48B0u32));
    write_u32(stack + 0x18, result_5);
    write_u32(stack + 0x1C, result_2);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 0x1C) as u32, (stack + 0x18) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A190, (this + 0x540) as u32, platform::rel(0x80B5_48C0u32));
    write_u32(stack + 8, result_7);
    write_u32(stack + 0xC, result_2);
    call6(0x8016_5C30, (this + 0x60C) as u32, (stack + 0xC) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0, 1);
    write_u32(stack + 0x14, result_7);
    call5(0x8016_5FD0, (this + 0x60C) as u32, (this + 0x544) as u32, (stack + 0x14) as u32, 0, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x18) as usize;
    call2(method_2, (this + 0x544) as u32, (this + 0x60C) as u32);
    let result_11 = call2(0x8023_A270, (this + 0x540) as u32, platform::rel(0x80B5_48C0u32));
    write_u32(this + 0x5DC, result_11);
    write_u32(stack, result_11);
    write_u32(stack + 4, result_2);
    call6(0x8016_7420, (this + 0x5E0) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0, 1);
    let field_5dc = read_u32(this + 0x5DC);
    write_u32(stack + 0x10, field_5dc);
    call5(0x8016_7800, (this + 0x5E0) as u32, (this + 0x544) as u32, (stack + 0x10) as u32, 0, 0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544_2 + 0x18) as usize;
    let result_14 = call2(method, (this + 0x544) as u32, (this + 0x5E0) as u32);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0020` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_8023a0b0_80ab0020(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, arg3.wrapping_add(0x540), platform::rel(0x80B5_48B0u32));
    write_u32(stack, result);
    call4(0x8016_51F0, arg3.wrapping_add(0x584), arg3.wrapping_add(0x544), stack as u32, 1);
    let global = read_f32(platform::rel(0x80B2_FA44usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x544), arg3.wrapping_add(0x584), global);
    let global_2 = read_f32(platform::rel(0x80B2_FA44usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call(arg3.wrapping_add(0x584), global_2);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB00A0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c3e0_80ab00a0(arg3: u32) -> u32 {
    call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x80B2_FA20u32));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Stores 4 fields, starting at `+0x338`.
///
/// # Original (untabled)
/// - Address: `0x80AB00F0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_338_80ab00f0(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_FA48usize));
    let global_2 = read_f32(0x8042_BB08);
    let global_3 = read_f32(0x8042_BB0C);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, fadds(f64::from(global), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(global), f64::from(global_2)));
    write_f32(this + 0x338, global_3);
    write_f32(this + 0x33C, global_3);
    write_f32(this + 0x340, fadds(f64::from(global), f64::from(global_2)));
    write_f32(this + 0x344, fadds(f64::from(global), f64::from(global_2)));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AB0140` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_801680e0_80ab0140(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FA4Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    write_u8(this + 0x5B8, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0210` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_80ab0210(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
    let result_2 = call5(0x8019_9390, global, 0x293, field_0, stack as u32, 0);
    result_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AB0410` (`d_enemiesNP`), 352 bytes.
pub unsafe fn create_80ab0410() -> u32 {
    let result = call1(0x8016_28C0, 0x9A8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_4CC8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_4CC8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x544), 0x8016_9CD0, 0x8016_9D20, 0x40, 5);
        call1(0x8016_9CD0, result.wrapping_add(0x684));
        call1(0x8016_9CD0, result.wrapping_add(0x6C4));
        call1(0x8016_8D10, result.wrapping_add(0x704));
        write_u32(result.wrapping_add(0x704) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x73C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x740) as usize, 0);
        write_u32(result.wrapping_add(0x744) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x748));
        write_u32(result.wrapping_add(0x73C) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x764) as usize, 0);
        write_u32(result.wrapping_add(0x768) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x76C) as usize, 0);
        write_u32(result.wrapping_add(0x770) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x774));
        write_u32(result.wrapping_add(0x768) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x790) as usize, 0);
        write_u32(result.wrapping_add(0x794) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x798) as usize, 0);
        write_u32(result.wrapping_add(0x79C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x7A0));
        write_u32(result.wrapping_add(0x794) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x7BC) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x7C0));
        call5(0x802D_C9A0, result.wrapping_add(0x8C0), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 5);
        call5(0x802D_C9A0, result.wrapping_add(0x8FC), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 5);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0810` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_80ab0810(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let global = read_f32(platform::rel(0x80B5_4B9Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80AB1A00`.
///
/// # Original (untabled)
/// - Address: `0x80AB0940` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab1a00_80ab0940(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_1A00usize), arg3);
    1
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80AB0970` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_3f4_80ab0970(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, object_4 as u32, arg3, 0);
    result
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB0990` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80ab0990(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB09C0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80ab1e00_80ab09c0(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let field_8_2 = u32::from(read_u16(object_4_2 + 8));
    let chosen: u32;
    if field_8 == 0x120 {
        let chosen_2: u32;
        if field_8_2 == 0x120 {
            let field_994 = read_u32(object_4 + 0x994);
            let chosen_3: u32;
            if field_994 != 0 {
                let result = call2(platform::rel(0x80AB_1E00usize), object_4 as u32, field_8_2);
                chosen_3 = result;
            } else {
                chosen_3 = object_4 as u32;
            }
            let field_994_2 = read_u32(object_4_2 + 0x994);
            let chosen_4: u32;
            if field_994_2 != 0 {
                let result_2 = call1(platform::rel(0x80AB_1E00usize), object_4_2 as u32);
                chosen_4 = result_2;
            } else {
                chosen_4 = chosen_3;
            }
            chosen_2 = chosen_4;
        } else {
            chosen_2 = object_4 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = object_4 as u32;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0A30` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_80065b80_80ab0a30(arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let field_134 = read_u32(object_4 + 0x134);
    call3(0x8006_5B80, object_4 as u32, field_134, 0);
    let field_134_2 = read_u32(object_4 + 0x134);
    write_u32(object_4 + 0x134, field_134_2.wrapping_add(1));
    if (field_134_2.wrapping_add(1) as i32) >= (8u32 as i32) {
        write_u32(object_4 + 0x134, 8);
    }
    let field_134_3 = read_u32(object_4 + 0x134);
    let result_3 = call2(0x8009_F710, arg3.wrapping_add(0x510), field_134_3);
    let global = read_f32(0x8042_CC88);
    let global_2 = read_u32(0x8042_A050);
    let global_3 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_2, arg3, result_3, field_0, global, global_3);
    if field_0 != 0xFFFF_FFFF {
        let global_4 = read_u32(0x8042_9FB0);
        call2(0x800C_EA20, global_4, field_0);
    }
    call1(platform::rel(0x80AB_1E00usize), object_4_2 as u32);
    write_u8(object_4_2 + 0x390, 1);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0B20` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_80065b80_80ab0b20(arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method_2, object_4 as u32);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let field_0 = u32::from(read_u8(result as usize));
    let method = read_u32(object_60_2 + 0x3E8) as usize;
    let result_2 = call1(method, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result_2 as i8 as u32, 0);
    let result_4 = call1(0x8009_F630, object_4 as u32);
    let global = read_f32(0x8042_CC88);
    let global_2 = read_u32(0x8042_A050);
    let global_3 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_2, arg3, result_4, field_0, global, global_3);
    if field_0 != 0xFFFF_FFFF {
        let global_4 = read_u32(0x8042_9FB0);
        call2(0x800C_EA20, global_4, field_0);
    }
    call1(platform::rel(0x80AB_1E00usize), object_4_2 as u32);
    write_u8(object_4_2 + 0x390, 1);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0DC0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c380_80ab0dc0(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x7C0));
    result_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB0E00` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_80168fe0_80ab0e00(this: usize) -> u32 {
    let field_98c = read_u32(this + 0x98C);
    if field_98c == 2 {
        let global = read_f32(platform::rel(0x80B2_FB08usize));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x704) as u32, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_FAE4usize));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x704) as u32, global_2);
    }
    let field_99a = u32::from(read_u8(this + 0x99A));
    write_u16(this + 0x100, 0);
    if field_99a != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let chosen: u32;
        if field_348 != 0 {
            let field_102 = read_u16(this + 0x102) as i16 as u32;
            if (field_102 as i32) <= 0 {
                let field_7f4d058c = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_FA74u32))) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7f4d058c as u16);
                let global_3 = read_f32(platform::rel(0x80B2_FAE4usize));
                let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                let result_3 = method_call((this + 0x73C) as u32, 0, global_3);
                let field_988 = read_u32(this + 0x988);
                let chosen_2: u32;
                if field_988 == 1 {
                    let global_4 = read_f32(platform::rel(0x80B2_FAE4usize));
                    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                    let result_4 = method_call((this + 0x794) as u32, 0, global_4);
                    chosen_2 = result_4;
                } else {
                    chosen_2 = result_3;
                }
                return chosen_2;
            }
            chosen = field_348 ^ 1;
        } else {
            let field_102_2 = read_u16(this + 0x102) as i16 as u32;
            let chosen_3: u32;
            if (field_102_2 as i32) < 0 {
                chosen_3 = field_348 ^ 1;
            } else {
                chosen_3 = field_348;
            }
            chosen = chosen_3;
        }
        let field_7f4d058c_2 = read_u16(((chosen.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_FA74u32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4d058c_2 as u16);
    }
    let global_5 = read_f32(platform::rel(0x80B2_FAE4usize));
    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
    let result_5 = method_call((this + 0x73C) as u32, 0, global_5);
    let field_988_2 = read_u32(this + 0x988);
    let chosen_4: u32;
    if field_988_2 == 1 {
        let global_6 = read_f32(platform::rel(0x80B2_FAE4usize));
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        let result_6 = method_call((this + 0x794) as u32, 0, global_6);
        chosen_4 = result_6;
    } else {
        chosen_4 = result_5;
    }
    chosen_4
}

/// Writes fixed values, starting at `+0x99A`.
///
/// # Original (untabled)
/// - Address: `0x80AB2030` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_99a_80ab2030(this: usize) {
    write_u8(this + 0x99A, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB2040` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab2040() {
}

/// Stores 2 fields, starting at `+0x99A`.
///
/// # Original (untabled)
/// - Address: `0x80AB21A0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_99a_80ab21a0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x99A, 1);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB21C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab21c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB22C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab22c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB2450` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab2450() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB2690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab2690() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB29B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab29b0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB2B40` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_802dca98_80ab2b40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x8FC), platform::rel(0x80A0_0200u32), 0xC, 5);
        call4(0x802D_CA98, arg3.wrapping_add(0x8C0), platform::rel(0x80A0_0200u32), 0xC, 5);
        call2(0x8008_C260, arg3.wrapping_add(0x7C0), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x794), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x768), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x73C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x704) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x704), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x6C4), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x684), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x544), 0x8016_9D20, 0x40, 5);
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
/// - Address: `0x80AB2C50` (`d_enemiesNP`), 1200 bytes.
pub unsafe fn step_through_8015f7c0_80ab2c50() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_4F60usize));
    let global_2 = read_u32(platform::rel(0x80B5_4F64usize));
    let global_3 = read_u32(platform::rel(0x80B5_4F68usize));
    let global_4 = read_u32(platform::rel(0x80B5_4F6Cusize));
    let global_5 = read_u32(platform::rel(0x80B5_4F70usize));
    let global_6 = read_u32(platform::rel(0x80B5_4F74usize));
    let global_7 = read_u32(platform::rel(0x80B5_4F78usize));
    let global_8 = read_u32(platform::rel(0x80B5_4F7Cusize));
    let global_9 = read_u32(platform::rel(0x80B5_4F80usize));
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
    method_call(platform::rel(0x80B7_4FD0u32), platform::rel(0x80B5_5038u32), platform::rel(0x80B5_4F78u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_4FD0usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_4FDCusize), local_d4);
    write_u32(platform::rel(0x80B7_4FE0usize), local_d8);
    write_u32(platform::rel(0x80B7_4FE4usize), local_dc);
    write_u32(platform::rel(0x80B7_4FE8usize), local_c8);
    write_u32(platform::rel(0x80B7_4FECusize), local_cc);
    write_u32(platform::rel(0x80B7_4FF0usize), local_d0);
    write_u32(platform::rel(0x80B7_4FF4usize), local_bc);
    write_u32(platform::rel(0x80B7_4FF8usize), local_c0);
    write_u32(platform::rel(0x80B7_4FFCusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4FD0u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_4FC0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B5_4F84usize));
    let global_11 = read_u32(platform::rel(0x80B5_4F88usize));
    let global_12 = read_u32(platform::rel(0x80B5_4F8Cusize));
    let global_13 = read_u32(platform::rel(0x80B5_4F90usize));
    let global_14 = read_u32(platform::rel(0x80B5_4F94usize));
    let global_15 = read_u32(platform::rel(0x80B5_4F98usize));
    let global_16 = read_u32(platform::rel(0x80B5_4F9Cusize));
    let global_17 = read_u32(platform::rel(0x80B5_4FA0usize));
    let global_18 = read_u32(platform::rel(0x80B5_4FA4usize));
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
    method_call(platform::rel(0x80B7_5010u32), platform::rel(0x80B5_5054u32), platform::rel(0x80B5_4F9Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_5010usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_501Cusize), local_b0);
    write_u32(platform::rel(0x80B7_5020usize), local_b4);
    write_u32(platform::rel(0x80B7_5024usize), local_b8);
    write_u32(platform::rel(0x80B7_5028usize), local_a4);
    write_u32(platform::rel(0x80B7_502Cusize), local_a8);
    write_u32(platform::rel(0x80B7_5030usize), local_ac);
    write_u32(platform::rel(0x80B7_5034usize), local_98);
    write_u32(platform::rel(0x80B7_5038usize), local_9c);
    write_u32(platform::rel(0x80B7_503Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5010u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_5000u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B5_4FA8usize));
    let global_20 = read_u32(platform::rel(0x80B5_4FACusize));
    let global_21 = read_u32(platform::rel(0x80B5_4FB0usize));
    let global_22 = read_u32(platform::rel(0x80B5_4FB4usize));
    let global_23 = read_u32(platform::rel(0x80B5_4FB8usize));
    let global_24 = read_u32(platform::rel(0x80B5_4FBCusize));
    let global_25 = read_u32(platform::rel(0x80B5_4FC0usize));
    let global_26 = read_u32(platform::rel(0x80B5_4FC4usize));
    let global_27 = read_u32(platform::rel(0x80B5_4FC8usize));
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
    method_call(platform::rel(0x80B7_5050u32), platform::rel(0x80B5_5070u32), platform::rel(0x80B5_4FC0u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_5050usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_505Cusize), local_8c);
    write_u32(platform::rel(0x80B7_5060usize), local_90);
    write_u32(platform::rel(0x80B7_5064usize), local_94);
    write_u32(platform::rel(0x80B7_5068usize), local_80);
    write_u32(platform::rel(0x80B7_506Cusize), local_84);
    write_u32(platform::rel(0x80B7_5070usize), local_88);
    write_u32(platform::rel(0x80B7_5074usize), local_74);
    write_u32(platform::rel(0x80B7_5078usize), local_78);
    write_u32(platform::rel(0x80B7_507Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5050u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_5040u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B5_4FCCusize));
    let global_29 = read_u32(platform::rel(0x80B5_4FD0usize));
    let global_30 = read_u32(platform::rel(0x80B5_4FD4usize));
    let global_31 = read_u32(platform::rel(0x80B5_4FD8usize));
    let global_32 = read_u32(platform::rel(0x80B5_4FDCusize));
    let global_33 = read_u32(platform::rel(0x80B5_4FE0usize));
    let global_34 = read_u32(platform::rel(0x80B5_4FE4usize));
    let global_35 = read_u32(platform::rel(0x80B5_4FE8usize));
    let global_36 = read_u32(platform::rel(0x80B5_4FECusize));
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
    method_call(platform::rel(0x80B7_5090u32), platform::rel(0x80B5_5094u32), platform::rel(0x80B5_4FE4u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_5090usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_509Cusize), local_68);
    write_u32(platform::rel(0x80B7_50A0usize), local_6c);
    write_u32(platform::rel(0x80B7_50A4usize), local_70);
    write_u32(platform::rel(0x80B7_50A8usize), local_5c);
    write_u32(platform::rel(0x80B7_50ACusize), local_60);
    write_u32(platform::rel(0x80B7_50B0usize), local_64);
    write_u32(platform::rel(0x80B7_50B4usize), local_50);
    write_u32(platform::rel(0x80B7_50B8usize), local_54);
    write_u32(platform::rel(0x80B7_50BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5090u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_5080u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B5_4FF0usize));
    let global_38 = read_u32(platform::rel(0x80B5_4FF4usize));
    let global_39 = read_u32(platform::rel(0x80B5_4FF8usize));
    let global_40 = read_u32(platform::rel(0x80B5_4FFCusize));
    let global_41 = read_u32(platform::rel(0x80B5_5000usize));
    let global_42 = read_u32(platform::rel(0x80B5_5004usize));
    let global_43 = read_u32(platform::rel(0x80B5_5008usize));
    let global_44 = read_u32(platform::rel(0x80B5_500Cusize));
    let global_45 = read_u32(platform::rel(0x80B5_5010usize));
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
    method_call(platform::rel(0x80B7_50D0u32), platform::rel(0x80B5_50B8u32), platform::rel(0x80B5_5008u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_50D0usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_50DCusize), local_44);
    write_u32(platform::rel(0x80B7_50E0usize), local_48);
    write_u32(platform::rel(0x80B7_50E4usize), local_4c);
    write_u32(platform::rel(0x80B7_50E8usize), local_38);
    write_u32(platform::rel(0x80B7_50ECusize), local_3c);
    write_u32(platform::rel(0x80B7_50F0usize), local_40);
    write_u32(platform::rel(0x80B7_50F4usize), local_2c);
    write_u32(platform::rel(0x80B7_50F8usize), local_30);
    write_u32(platform::rel(0x80B7_50FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_50D0u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_50C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B5_5014usize));
    let global_47 = read_u32(platform::rel(0x80B5_5018usize));
    let global_48 = read_u32(platform::rel(0x80B5_501Cusize));
    let global_49 = read_u32(platform::rel(0x80B5_5020usize));
    let global_50 = read_u32(platform::rel(0x80B5_5024usize));
    let global_51 = read_u32(platform::rel(0x80B5_5028usize));
    let global_52 = read_u32(platform::rel(0x80B5_502Cusize));
    let global_53 = read_u32(platform::rel(0x80B5_5030usize));
    let global_54 = read_u32(platform::rel(0x80B5_5034usize));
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
    method_call(platform::rel(0x80B7_5110u32), platform::rel(0x80B5_50E0u32), platform::rel(0x80B5_502Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5110usize), platform::rel(0x80B5_50FCu32));
    write_u32(platform::rel(0x80B7_511Cusize), local_20);
    write_u32(platform::rel(0x80B7_5120usize), local_24);
    write_u32(platform::rel(0x80B7_5124usize), local_28);
    write_u32(platform::rel(0x80B7_5128usize), local_14);
    write_u32(platform::rel(0x80B7_512Cusize), local_18);
    write_u32(platform::rel(0x80B7_5130usize), local_1c);
    write_u32(platform::rel(0x80B7_5134usize), global_46);
    write_u32(platform::rel(0x80B7_5138usize), local_c);
    write_u32(platform::rel(0x80B7_513Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_5110u32), platform::rel(0x80AB_3100u32), platform::rel(0x80B7_5100u32), local_c, global_46, local_1c, local_18, local_14);
    result_12
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB3160` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ab3160(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AB31F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ab31f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 2 fields, starting at `+0x150`.
///
/// # Original (untabled)
/// - Address: `0x80AB3730` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_150_80ab3730() -> u32 {
    let pointer = read_u32(0x8042_9F10) as usize;
    let field_150 = read_u32(pointer + 0x150);
    write_u32(pointer + 0x150, field_150.wrapping_sub(1));
    let pointer_2 = read_u32(0x8042_9F10) as usize;
    let field_150_2 = read_u32(pointer_2 + 0x150);
    if (field_150_2 as i32) < 0 {
        write_u32(pointer_2 + 0x150, 0);
    }
    1
}

/// Calls `0x800A0150`.
///
/// # Original (untabled)
/// - Address: `0x80AB3770` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800a0150_80ab3770(this: usize, arg4: u32, arg5: u32) -> u32 {
    let field_871 = u32::from(read_u8(this + 0x871));
    let chosen: u32;
    if field_871 == 0 {
        let result = call4(0x800A_0150, this as u32, arg4, arg5, 1);
        chosen = result;
    } else {
        chosen = 1;
    }
    chosen
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AB37B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn set_e8_80ab37b0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4d0430 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FBD0u32))) as usize);
    write_f32(this + 0xE8, field_7f4d0430);
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB37D0` (`d_enemiesNP`), 420 bytes.
pub unsafe fn step_through_virtual_80ab37d0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_5 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_5, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_8 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_8, result, platform::rel(0x80B7_5150u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_6 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_6, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_9 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_9, result_3, platform::rel(0x80B7_5190u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_11 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_11, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_10 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_10, result_5, 0x8035_356C);
            let chosen_2: u32;
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 != 0 {
                let field_e8 = read_f32(this + 0xE8);
                let field_348 = u32::from(read_u8(this + 0x348));
                write_u8(this + 0x348, (field_348 ^ 1) as u8);
                write_f32(this + 0xE8, -field_e8);
                chosen_2 = result_6;
            } else {
                let object_394_4 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394_4 + 0x28) as usize;
                let result_7 = call1(method, (this + 0x394) as u32);
                let vtable_4 = read_u32(result_7 as usize) as usize;
                let method_2 = read_u32(vtable_4 + 0x14) as usize;
                let result_8 = call2(method_2, result_7, 0x8035_352C);
                let chosen_3: u32;
                if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                    let object_394_5 = read_u32(this + 0x394) as usize;
                    let method_3 = read_u32(object_394_5 + 0x28) as usize;
                    let result_9 = call1(method_3, (this + 0x394) as u32);
                    let vtable_5 = read_u32(result_9 as usize) as usize;
                    let method_7 = read_u32(vtable_5 + 0x14) as usize;
                    let result_10 = call2(method_7, result_9, platform::rel(0x80B7_5210u32));
                    let chosen_4: u32;
                    if (0u32.wrapping_sub(result_10) | result_10) >> 31 == 0 {
                        let object_60 = read_u32(this + 0x60) as usize;
                        let method_4 = read_u32(object_60 + 0xD4) as usize;
                        let result_11 = call2(method_4, this as u32, 0x8035_352C);
                        chosen_4 = result_11;
                    } else {
                        chosen_4 = result_10;
                    }
                    chosen_3 = chosen_4;
                } else {
                    chosen_3 = result_8;
                }
                chosen_2 = chosen_3;
            }
            return chosen_2;
        }
        chosen = result_4;
    } else {
        chosen = result_2;
    }
    let field_e8_2 = read_f32(this + 0xE8);
    write_f32(this + 0xE8, -field_e8_2);
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB3980` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_800b8700_80ab3980(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_FBFCusize));
    let global_2 = read_f32(platform::rel(0x80B2_FBF8usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, field_ac);
    let global_3 = read_f32(platform::rel(0x80B2_FBDCusize));
    write_u32(stack + 0x1C, 0);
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
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global_3);
    write_f32(stack + 0x38, global_3);
    write_f32(stack + 0x3C, global_3);
    write_f32(stack + 0x40, global_3);
    write_f32(stack + 0x44, global_3);
    write_f32(stack + 0x48, global_3);
    write_f32(stack + 0x4C, global_3);
    write_f32(stack + 0x50, global_3);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B2_FB98u32), global, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Stores 7 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AB3A90` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_e8_80ab3a90(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_FBDCusize));
    let global_2 = read_f32(0x8042_B4D0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_u8(this + 0x870, 0);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB3AD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab3ad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB3C70` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80ab3c70() {
}

/// Calls `0x80AB3E00`.
///
/// # Original (untabled)
/// - Address: `0x80AB3C80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ab3e00_80ab3c80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AB_3E00usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB3DF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab3df0() {
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AB4000` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_8008c380_80ab4000(this: usize) -> u32 {
    write_u16(this + 0x500, 0x28);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80AB4010` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_80ab4010(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AB4020` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80ab4020(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_34EC);
    result
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AB4050` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_8008c380_80ab4050(this: usize) -> u32 {
    write_u8(this + 0x36C, 2);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB4060` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab4060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB4190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab4190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB4370` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab4370() {
}

/// Calls the virtual method in slot `+0x2A4`.
///
/// # Original (untabled)
/// - Address: `0x80AB4690` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2a4_80ab4690(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A4) as usize;
    let result = call1(method, this as u32);
    result
}

/// Reads the field at `+0x5F0`.
///
/// # Original (untabled)
/// - Address: `0x80AB46A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn get_5f0_80ab46a0(this: usize) -> u32 {
    let field_5f0 = read_u32(this + 0x5F0);
    field_5f0
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AB46B0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_801680e0_80ab46b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FBF8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    let field_5f4 = read_f32(this + 0x5F4);
    write_f32(this + 0xE8, field_5f4);
    write_u32(this + 0x5F0, 0);
    result
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AB4700` (`d_enemiesNP`), 92 bytes.
pub unsafe fn call_801680e0_80ab4700(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FC04usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global);
    let field_e8 = read_f32(this + 0xE8);
    let global_2 = read_f32(platform::rel(0x80B2_FBDCusize));
    write_f32(this + 0x5F4, field_e8);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u32(this + 0x5F0, 1);
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB4760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab4760() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB4770` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80ab4770(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_2 = read_u32(object_5c0 + 0x14) as usize;
    let result_2 = call1(method_2, (this + 0x5C0) as u32);
    result_2
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AB47C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80ab47c0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB47D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab47d0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB47E0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_8006ced0_80ab47e0(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, (stack + 8) as u32, arg3);
    let result_2 = call1(0x8006_9530, arg5);
    let global = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (stack + 8) as u32);
    let result_4 = call4(0x8019_7F00, global, 0x173, stack as u32, result_2);
    result_4
}

/// Calls `0x800A0FB0`.
///
/// # Original (untabled)
/// - Address: `0x80AB4850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a0fb0_80ab4850(arg3: u32) -> u32 {
    let result = call1(0x800A_0FB0, arg3);
    result
}

/// Calls `0x800A1190`.
///
/// # Original (untabled)
/// - Address: `0x80AB4860` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_800a1190_80ab4860(arg3: u32, arg4: u32) -> u32 {
    let result = call3(0x800A_1190, arg3, arg4, 1);
    result
}

/// Calls the virtual method in slot `+0x2E4`.
///
/// # Original (untabled)
/// - Address: `0x80AB4870` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2e4_80ab4870(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2E4) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB4880` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_virtual_80ab4880(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_5250u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method, result_3, platform::rel(0x80B7_5210u32));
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
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AB4940` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ab4940() -> u32 {
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB4950` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_8016d4b0_80ab4950(this: usize, arg4: u32) {
    if (this as u32) != 0 {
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
/// - Address: `0x80AB5020` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ab5020(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AB50B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ab50b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB51C0` (`d_enemiesNP`), 388 bytes.
pub unsafe fn step_through_80ab5350_80ab51c0(this: usize) -> u32 {
    call1(platform::rel(0x80AB_5350usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_FCE0usize));
    let global_2 = read_f32(platform::rel(0x80B2_FCE4usize));
    let global_3 = read_f32(platform::rel(0x80B2_FCE8usize));
    let global_4 = read_f32(platform::rel(0x80B2_FCECusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x102, 0x4000);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_FC7Cu32), platform::rel(0x80B2_FC70u32), platform::rel(0x80B2_FC88u32), global_3, global_2, global);
    call1(platform::rel(0x80AB_5CC0usize), this as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_FCA0u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_7f4d0368 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FC98u32))) as usize);
    let global_5 = read_f32(platform::rel(0x80B2_FCD8usize));
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x564, field_ac);
    write_f32(this + 0x568, field_b0);
    write_f32(this + 0x56C, field_b4);
    let method_call = platform::guest_fn!(0x8007_2BC0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    let result_6 = method_call((this + 0x1EC) as u32, platform::rel(0x80B2_FC98u32), field_7f4d0368, field_b4, field_b0, field_ac);
    if result_6 != 0 {
        let global_6 = read_f32(platform::rel(0x80B2_FCE4usize));
        let global_7 = read_f32(platform::rel(0x80B2_FCF0usize));
        write_f32(this + 0xF4, (f64::from(field_7f4d0368) * f64::from(global_5)) as f32);
        write_f32(this + 0xF8, global_7);
        write_f32(this + 0xFC, global_6);
        write_f32(this + 0xE8, (f64::from(field_7f4d0368) * f64::from(global_5)) as f32);
        write_f32(this + 0xEC, global_6);
        write_f32(this + 0xF0, global_6);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_53D0u32), global_7);
    } else {
        let global_8 = read_f32(platform::rel(0x80B2_FCE4usize));
        let global_9 = read_f32(platform::rel(0x80B2_FCF0usize));
        write_f32(this + 0xF4, global_8);
        write_f32(this + 0xF8, global_9);
        write_f32(this + 0xFC, global_8);
        write_f32(this + 0xE8, global_8);
        write_f32(this + 0xEC, global_9);
        write_f32(this + 0xF0, global_8);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_5350u32), global_8);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB5400` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80ab54b0_80ab5400(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80AB_54B0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AB5460` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80ab5460(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB5490` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab5490() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AB54A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ab54a0() -> u32 {
    1
}

/// Calls `0x80AB5710`.
///
/// # Original (untabled)
/// - Address: `0x80AB55A0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn call_80ab5710_80ab55a0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x156 {
        let field_55c = read_u32(this + 0x55C);
        let chosen_2: u32;
        if field_55c != 0 {
            write_u32(this + 0x55C, 0);
            chosen_2 = this as u32;
        } else {
            let result = call2(platform::rel(0x80AB_5710usize), this as u32, object_4 as u32);
            write_u32(this + 0x55C, 1);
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
/// - Address: `0x80AB5600` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_800964a0_80ab5600(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 1);
    let chosen: u32;
    if result == 0 {
        let object_4 = read_u32(arg5 + 4) as usize;
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 3);
        let result_3 = call1(platform::rel(0x80AB_5E50usize), arg3);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB5670` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80ab5670(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call4(0x8009_64A0, arg3, arg4, arg5, 1);
    let chosen: u32;
    if result == 0 {
        let result_2 = call3(0x8009_5C80, arg3, arg4, arg5);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Stores 3 fields, starting at `+0x11C`.
///
/// # Original (untabled)
/// - Address: `0x80AB5EF0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_11c_80ab5ef0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_FD28usize));
    write_f32(this + 0x11C, global);
    write_u16(this + 0x550, 0xC00);
    write_u16(this + 0x552, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB5F10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab5f10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB6090` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab6090() {
}

/// Stores 2 fields, starting at `+0x558`.
///
/// # Original (untabled)
/// - Address: `0x80AB6250` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_558_80ab6250(this: usize) {
    let global = read_f32(platform::rel(0x80B2_FD2Cusize));
    write_f32(this + 0x558, global);
    write_u16(this + 0x104, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB6270` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab6270() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB64D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab64d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB64E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab64e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB64F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab64f0() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80AB6500` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80ab6500(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB6530` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80ab6530(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AB6560` (`d_enemiesNP`), 36 bytes.
pub unsafe fn call_slot_d4_80ab6560(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FD58usize));
    write_f32(this + 0xEC, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_5390u32));
    result
}

/// Calls `0x80AB5E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB6590` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab5e50_80ab6590(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_5E50usize), arg3);
    1
}

/// Calls `0x80AB5E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB65C0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab5e50_80ab65c0(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_5E50usize), arg3);
    1
}

/// Calls `0x80AB5E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB65F0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab5e50_80ab65f0(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_5E50usize), arg3);
    1
}

/// Calls `0x80AB5E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB6620` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab5e50_80ab6620(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_5E50usize), arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AB6650` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ab6650() -> u32 {
    0
}

/// Calls `0x80AB5E50`.
///
/// # Original (untabled)
/// - Address: `0x80AB6660` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80ab5e50_80ab6660(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_5E50usize), arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB6690` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_80ab6690(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB6710` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80ab6710() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_5928usize));
    let global_2 = read_u32(platform::rel(0x80B5_592Cusize));
    let global_3 = read_u32(platform::rel(0x80B5_5930usize));
    let global_4 = read_u32(platform::rel(0x80B5_5934usize));
    let global_5 = read_u32(platform::rel(0x80B5_5938usize));
    let global_6 = read_u32(platform::rel(0x80B5_593Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_5940usize));
    let global_8 = read_u32(platform::rel(0x80B5_5944usize));
    let global_9 = read_u32(platform::rel(0x80B5_5948usize));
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
    method_call(platform::rel(0x80B7_5350u32), platform::rel(0x80B5_59B8u32), platform::rel(0x80B5_5940u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_5350usize), platform::rel(0x80B5_5A40u32));
    write_u32(platform::rel(0x80B7_535Cusize), local_8c);
    write_u32(platform::rel(0x80B7_5360usize), local_90);
    write_u32(platform::rel(0x80B7_5364usize), local_94);
    write_u32(platform::rel(0x80B7_5368usize), local_80);
    write_u32(platform::rel(0x80B7_536Cusize), local_84);
    write_u32(platform::rel(0x80B7_5370usize), local_88);
    write_u32(platform::rel(0x80B7_5374usize), local_74);
    write_u32(platform::rel(0x80B7_5378usize), local_78);
    write_u32(platform::rel(0x80B7_537Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5350u32), platform::rel(0x80AB_6A50u32), platform::rel(0x80B7_5340u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_594Cusize));
    let global_11 = read_u32(platform::rel(0x80B5_5950usize));
    let global_12 = read_u32(platform::rel(0x80B5_5954usize));
    let global_13 = read_u32(platform::rel(0x80B5_5958usize));
    let global_14 = read_u32(platform::rel(0x80B5_595Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_5960usize));
    let global_16 = read_u32(platform::rel(0x80B5_5964usize));
    let global_17 = read_u32(platform::rel(0x80B5_5968usize));
    let global_18 = read_u32(platform::rel(0x80B5_596Cusize));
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
    method_call(platform::rel(0x80B7_5390u32), platform::rel(0x80B5_59DCu32), platform::rel(0x80B5_5964u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_5390usize), platform::rel(0x80B5_5A40u32));
    write_u32(platform::rel(0x80B7_539Cusize), local_68);
    write_u32(platform::rel(0x80B7_53A0usize), local_6c);
    write_u32(platform::rel(0x80B7_53A4usize), local_70);
    write_u32(platform::rel(0x80B7_53A8usize), local_5c);
    write_u32(platform::rel(0x80B7_53ACusize), local_60);
    write_u32(platform::rel(0x80B7_53B0usize), local_64);
    write_u32(platform::rel(0x80B7_53B4usize), local_50);
    write_u32(platform::rel(0x80B7_53B8usize), local_54);
    write_u32(platform::rel(0x80B7_53BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5390u32), platform::rel(0x80AB_6A50u32), platform::rel(0x80B7_5380u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_5970usize));
    let global_20 = read_u32(platform::rel(0x80B5_5974usize));
    let global_21 = read_u32(platform::rel(0x80B5_5978usize));
    let global_22 = read_u32(platform::rel(0x80B5_597Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_5980usize));
    let global_24 = read_u32(platform::rel(0x80B5_5984usize));
    let global_25 = read_u32(platform::rel(0x80B5_5988usize));
    let global_26 = read_u32(platform::rel(0x80B5_598Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_5990usize));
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
    method_call(platform::rel(0x80B7_53D0u32), platform::rel(0x80B5_59FCu32), platform::rel(0x80B5_5988u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_53D0usize), platform::rel(0x80B5_5A40u32));
    write_u32(platform::rel(0x80B7_53DCusize), local_44);
    write_u32(platform::rel(0x80B7_53E0usize), local_48);
    write_u32(platform::rel(0x80B7_53E4usize), local_4c);
    write_u32(platform::rel(0x80B7_53E8usize), local_38);
    write_u32(platform::rel(0x80B7_53ECusize), local_3c);
    write_u32(platform::rel(0x80B7_53F0usize), local_40);
    write_u32(platform::rel(0x80B7_53F4usize), local_2c);
    write_u32(platform::rel(0x80B7_53F8usize), local_30);
    write_u32(platform::rel(0x80B7_53FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_53D0u32), platform::rel(0x80AB_6A50u32), platform::rel(0x80B7_53C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_5994usize));
    let global_29 = read_u32(platform::rel(0x80B5_5998usize));
    let global_30 = read_u32(platform::rel(0x80B5_599Cusize));
    let global_31 = read_u32(platform::rel(0x80B5_59A0usize));
    let global_32 = read_u32(platform::rel(0x80B5_59A4usize));
    let global_33 = read_u32(platform::rel(0x80B5_59A8usize));
    let global_34 = read_u32(platform::rel(0x80B5_59ACusize));
    let global_35 = read_u32(platform::rel(0x80B5_59B0usize));
    let global_36 = read_u32(platform::rel(0x80B5_59B4usize));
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
    method_call(platform::rel(0x80B7_5410u32), platform::rel(0x80B5_5A20u32), platform::rel(0x80B5_59ACu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5410usize), platform::rel(0x80B5_5A40u32));
    write_u32(platform::rel(0x80B7_541Cusize), local_20);
    write_u32(platform::rel(0x80B7_5420usize), local_24);
    write_u32(platform::rel(0x80B7_5424usize), local_28);
    write_u32(platform::rel(0x80B7_5428usize), local_14);
    write_u32(platform::rel(0x80B7_542Cusize), local_18);
    write_u32(platform::rel(0x80B7_5430usize), local_1c);
    write_u32(platform::rel(0x80B7_5434usize), global_28);
    write_u32(platform::rel(0x80B7_5438usize), local_c);
    write_u32(platform::rel(0x80B7_543Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_5410u32), platform::rel(0x80AB_6A50u32), platform::rel(0x80B7_5400u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB6AB0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ab6ab0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AB6B40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ab6b40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 4 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80AB6DA0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_164_80ab6da0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4d0288 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FD78u32))) as usize);
    let field_7f4d0298 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FD68u32))) as usize);
    let field_7f4d0268 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FD98u32))) as usize);
    let field_7f4d0278 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FD88u32))) as usize);
    write_f32(this + 0x164, field_7f4d0298);
    write_f32(this + 0x168, field_7f4d0288);
    write_f32(this + 0x16C, field_7f4d0278);
    write_f32(this + 0x170, field_7f4d0268);
    field_7f4d0288
}

/// Stores 3 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80AB6E30` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_164_80ab6e30(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B2_FD68usize));
    let global_2 = read_f32(platform::rel(0x80B2_FD88usize));
    let global_3 = read_f32(platform::rel(0x80B2_FD98usize));
    write_f32(this + 0x164, (f64::from(global) * f64::from(field_dc)) as f32);
    write_f32(this + 0x16C, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_dc)) as f32);
    (f64::from(global_2) * f64::from(field_dc)) as f32
}

/// Stores 3 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80AB6E70` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_164_80ab6e70(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B2_FD6Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_FD8Cusize));
    let global_3 = read_f32(platform::rel(0x80B2_FD9Cusize));
    write_f32(this + 0x164, (f64::from(global) * f64::from(field_dc)) as f32);
    write_f32(this + 0x16C, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_dc)) as f32);
    (f64::from(global_2) * f64::from(field_dc)) as f32
}

/// Stores 3 fields, starting at `+0x168`.
///
/// # Original (untabled)
/// - Address: `0x80AB6EB0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_168_80ab6eb0(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B2_FD80usize));
    let global_2 = read_f32(platform::rel(0x80B2_FD90usize));
    let global_3 = read_f32(platform::rel(0x80B2_FDA0usize));
    write_f32(this + 0x168, (f64::from(global) * f64::from(field_dc)) as f32);
    write_f32(this + 0x16C, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_dc)) as f32);
    (f64::from(global_2) * f64::from(field_dc)) as f32
}

/// Stores 3 fields, starting at `+0x168`.
///
/// # Original (untabled)
/// - Address: `0x80AB6EF0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_168_80ab6ef0(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B2_FD84usize));
    let global_2 = read_f32(platform::rel(0x80B2_FD94usize));
    let global_3 = read_f32(platform::rel(0x80B2_FDA4usize));
    write_f32(this + 0x168, (f64::from(global) * f64::from(field_dc)) as f32);
    write_f32(this + 0x16C, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_dc)) as f32);
    (f64::from(global_2) * f64::from(field_dc)) as f32
}

/// Calls `0x80A07D40`.
///
/// # Original (untabled)
/// - Address: `0x80AB6F80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a07d40_80ab6f80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_7D40usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB6F90` (`d_enemiesNP`), 240 bytes.
pub unsafe fn step_through_80ab6df0_80ab6f90(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let method = read_u32(object_5f8 + 0x14) as usize;
    call1(method, (this + 0x5F8) as u32);
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let field_dc = read_f32(this + 0xDC);
            let global = read_f32(platform::rel(0x80B2_FDE4usize));
            let global_2 = read_f32(platform::rel(0x80B2_FDE0usize));
            write_f32(this + 0xDC, fsubs(f64::from(field_dc), f64::from(global)));
            if fsubs(f64::from(field_dc), f64::from(global)) < global_2 {
                write_f32(this + 0xDC, global_2);
                let object_60 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
                method_call(this as u32, platform::rel(0x80B7_544Cu32), fsubs(f64::from(field_dc), f64::from(global)), field_dc);
            }
            let field_dc_2 = read_f32(this + 0xDC);
            write_f32(this + 0xE0, field_dc_2);
            let result_3 = call1(platform::rel(0x80AB_6DF0usize), this as u32);
            return result_3;
        }
    } else {
        let field_dc_3 = read_f32(this + 0xDC);
        let global_3 = read_f32(platform::rel(0x80B2_FDE4usize));
        let global_4 = read_f32(platform::rel(0x80B2_FDE8usize));
        write_f32(this + 0xDC, fadds(f64::from(field_dc_3), f64::from(global_3)));
        if fadds(f64::from(field_dc_3), f64::from(global_3)) > global_4 {
            write_f32(this + 0xDC, global_4);
        }
        let field_994 = u32::from(read_u16(this + 0x994));
        write_u16(this + 0x994, field_994.wrapping_sub(1) as u16);
        if field_994.wrapping_sub(1) & 0xFFFF == 0 {
            write_u32(this + 0x360, 2);
            let field_dc_4 = read_f32(this + 0xDC);
            write_f32(this + 0xE0, field_dc_4);
            let method_call = platform::guest_fn!(platform::rel(0x80AB_6DF0usize), fn(u32, f32, f32) -> u32);
            let result_4 = method_call(this as u32, fadds(f64::from(field_dc_3), f64::from(global_3)), field_dc_3);
            return result_4;
        }
    }
    let field_dc_5 = read_f32(this + 0xDC);
    write_f32(this + 0xE0, field_dc_5);
    let result_5 = call1(platform::rel(0x80AB_6DF0usize), this as u32);
    result_5
}

/// Writes fixed values, starting at `+0x994`.
///
/// # Original (untabled)
/// - Address: `0x80AB7080` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_994_80ab7080(this: usize) {
    write_u16(this + 0x994, 0x8C);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB7090` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab7090() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB70A0` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_virtual_80ab70a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let method_3 = read_u32(object_5f8 + 0x14) as usize;
    call1(method_3, (this + 0x5F8) as u32);
    let field_994 = u32::from(read_u16(this + 0x994));
    write_u16(this + 0x994, field_994.wrapping_sub(1) as u16);
    let chosen: u32;
    if field_994.wrapping_sub(1) & 0xFFFF == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method, this as u32, platform::rel(0x80B7_548Cu32));
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if field_994.wrapping_sub(1) & 0xFFFF < 0x28 {
            let field_348 = u32::from(read_u8(this + 0x348));
            let field_ac = read_f32(this + 0xAC);
            let field_7f4916d8 = read_f32(((field_348 << 3).wrapping_add(platform::rel(0x80B6_E928u32))) as usize);
            let field_7f4916d4 = read_f32(((field_348 << 3).wrapping_add(platform::rel(0x80B6_E92Cu32))) as usize);
            let global = read_f32(platform::rel(0x80B2_FDECusize));
            write_f32(stack, fadds(f64::from(field_ac), f64::from(field_7f4916d8)));
            let field_b0 = read_f32(this + 0xB0);
            write_f32(stack + 8, global);
            write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_7f4916d4)));
            let object_998 = read_u32(this + 0x998) as usize;
            let method_4 = read_u32(object_998 + 0xA0) as usize;
            let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x998) as u32, platform::rel(0x80B5_5A84u32), 0, stack as u32, 0, 0, fadds(f64::from(field_b0), f64::from(field_7f4916d4)), field_b0);
            let object_ac0 = read_u32(this + 0xAC0) as usize;
            let method_2 = read_u32(object_ac0 + 0xA0) as usize;
            let result_4 = call6(method_2, (this + 0xAC0) as u32, platform::rel(0x80B5_5A98u32), 0, stack as u32, 0, 0);
            chosen_2 = result_4;
        } else {
            chosen_2 = field_994;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AB71B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ab71b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB71C0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80ab71c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_548Cu32));
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7390` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80ab7640_80ab7390() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_5D5Cusize));
    let global_2 = read_u32(platform::rel(0x80B5_5D60usize));
    let global_3 = read_u32(platform::rel(0x80B5_5D64usize));
    let global_4 = read_u32(platform::rel(0x80B5_5D68usize));
    let global_5 = read_u32(platform::rel(0x80B5_5D6Cusize));
    let global_6 = read_u32(platform::rel(0x80B5_5D70usize));
    let global_7 = read_u32(platform::rel(0x80B5_5D74usize));
    let global_8 = read_u32(platform::rel(0x80B5_5D78usize));
    let global_9 = read_u32(platform::rel(0x80B5_5D7Cusize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80AB_7640usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B5_5D74u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_544Cu32), platform::rel(0x80B5_5DA8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_5458usize), local_44);
    write_u32(platform::rel(0x80B7_545Cusize), local_48);
    write_u32(platform::rel(0x80B7_5460usize), local_4c);
    write_u32(platform::rel(0x80B7_5464usize), local_38);
    write_u32(platform::rel(0x80B7_5468usize), local_3c);
    write_u32(platform::rel(0x80B7_546Cusize), local_40);
    write_u32(platform::rel(0x80B7_5470usize), local_2c);
    write_u32(platform::rel(0x80B7_5474usize), local_30);
    write_u32(platform::rel(0x80B7_5478usize), local_34);
    write_u32(platform::rel(0x80B7_544Cusize), platform::rel(0x80B5_5DE8u32));
    write_u32(platform::rel(0x80B7_547Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_544Cu32), platform::rel(0x80AB_75D0u32), platform::rel(0x80B7_5440u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B5_5D80usize));
    let global_11 = read_u32(platform::rel(0x80B5_5D84usize));
    let global_12 = read_u32(platform::rel(0x80B5_5D88usize));
    let global_13 = read_u32(platform::rel(0x80B5_5D8Cusize));
    let global_14 = read_u32(platform::rel(0x80B5_5D90usize));
    let global_15 = read_u32(platform::rel(0x80B5_5D94usize));
    let global_16 = read_u32(platform::rel(0x80B5_5D98usize));
    let global_17 = read_u32(platform::rel(0x80B5_5D9Cusize));
    let global_18 = read_u32(platform::rel(0x80B5_5DA0usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80AB_7630usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B5_5D98u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_548Cu32), platform::rel(0x80B5_5DC8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5498usize), local_20);
    write_u32(platform::rel(0x80B7_549Cusize), local_24);
    write_u32(platform::rel(0x80B7_54A0usize), local_28);
    write_u32(platform::rel(0x80B7_54A4usize), local_14);
    write_u32(platform::rel(0x80B7_54A8usize), local_18);
    write_u32(platform::rel(0x80B7_54ACusize), local_1c);
    write_u32(platform::rel(0x80B7_54B0usize), local_8);
    write_u32(platform::rel(0x80B7_54B4usize), local_c);
    write_u32(platform::rel(0x80B7_54B8usize), local_10);
    write_u32(platform::rel(0x80B7_548Cusize), platform::rel(0x80B5_5DE8u32));
    write_u32(platform::rel(0x80B7_54BCusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_548Cu32), platform::rel(0x80AB_75D0u32), platform::rel(0x80B7_5480u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7650` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80ab7730_80ab7650(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AB_7730usize), field_30);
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
/// - Address: `0x80AB78A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ab78a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7A30` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_8006d090_80ab7a30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FE0Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_FDF0u32), 0, platform::rel(0x80B2_FE00u32));
    let field_391 = u32::from(read_u8(this + 0x391));
    let global_2 = read_f32(platform::rel(0x80B2_FE10usize));
    let global_3 = read_f32(platform::rel(0x80B2_FE14usize));
    let global_4 = read_f32(platform::rel(0x80B2_FE18usize));
    let global_5 = read_f32(platform::rel(0x80B2_FE1Cusize));
    let global_6 = read_f32(0x8042_BB08);
    let global_7 = read_f32(0x8042_BB0C);
    let field_7fbd44e0 = read_f32(((field_391 << 2).wrapping_sub(0x7FBD_44E0)) as usize);
    let global_8 = read_f32(platform::rel(0x80B2_FE20usize));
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
    write_u16(this + 0x748, 4);
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global_5);
    write_f32(this + 0x16C, global_8);
    write_f32(this + 0x170, global_5);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 1, 0, 4, field_391 << 2, global_5, field_7fbd44e0, global_7, global_6, global_4, global_3, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_3 = call2(method, this as u32, 0x8035_35EC);
    result_3
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AB7B40` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80ab7b40(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4d01d8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FE28u32))) as usize);
    let global = read_f32(platform::rel(0x80B2_FE10usize));
    write_f32(this + 0xE8, field_7f4d01d8);
    write_f32(this + 0xEC, global);
    field_7f4d01d8
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7B70` (`d_enemiesNP`), 396 bytes.
pub unsafe fn step_through_80070cb0_80ab7b70(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_FE30usize));
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    let result = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result != 0 {
        let global_2 = read_f32(platform::rel(0x80B2_FE1Cusize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x584) as u32, global_2);
        if result_2 == 0 {
            let global_3 = read_f32(platform::rel(0x80B2_FE34usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_3 = method_call((this + 0x584) as u32, global_3);
            if result_3 == 0 {
                let global_4 = read_f32(platform::rel(0x80B2_FE3Cusize));
                let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                let result_4 = method_call((this + 0x584) as u32, global_4);
                if result_4 == 0 {
                    let global_5 = read_f32(platform::rel(0x80B2_FE40usize));
                    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                    let result_5 = method_call((this + 0x584) as u32, global_5);
                    if result_5 == 0 {
                        return result_5;
                    }
                }
                let field_728 = read_f32(this + 0x728);
                let global_6 = read_f32(platform::rel(0x80B2_FE38usize));
                let field_72c = read_f32(this + 0x72C);
                let field_724 = read_f32(this + 0x724);
                write_f32(stack + 0xC, field_724);
                write_f32(stack + 0x10, fsubs(f64::from(field_728), f64::from(global_6)));
                write_f32(stack + 0x14, field_72c);
                let method_call = platform::guest_fn!(0x8007_0720, fn(u32, f32, f32, f32) -> u32);
                let result_6 = method_call((this + 0x1EC) as u32, field_728, field_724, field_72c);
                let chosen_2: u32;
                if result_6 & 0xFFFF == 0xC {
                    let result_7 = call5(0x8016_C890, platform::rel(0x80B5_5E5Cu32), 0, (stack + 0xC) as u32, 0, stack as u32);
                    chosen_2 = result_7;
                } else {
                    let result_8 = call5(0x8016_C890, platform::rel(0x80B5_5E70u32), 0, (stack + 0xC) as u32, 0, stack as u32);
                    chosen_2 = result_8;
                }
                return chosen_2;
            }
        }
        let field_71c = read_f32(this + 0x71C);
        let global_7 = read_f32(platform::rel(0x80B2_FE38usize));
        let field_720 = read_f32(this + 0x720);
        let field_718 = read_f32(this + 0x718);
        write_f32(stack + 0xC, field_718);
        write_f32(stack + 0x10, fsubs(f64::from(field_71c), f64::from(global_7)));
        write_f32(stack + 0x14, field_720);
        let method_call = platform::guest_fn!(0x8007_0720, fn(u32, f32, f32, f32) -> u32);
        let result_9 = method_call((this + 0x1EC) as u32, field_71c, field_718, field_720);
        if result_9 & 0xFFFF != 0xC {
            let result_10 = call5(0x8016_C890, platform::rel(0x80B5_5E70u32), 0, (stack + 0xC) as u32, 0, stack as u32);
            return result_10;
        }
        let result_11 = call5(0x8016_C890, platform::rel(0x80B5_5E5Cu32), 0, (stack + 0xC) as u32, 0, stack as u32);
        chosen = result_11;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7D00` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8006a4b0_80ab7d00(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_748 = read_u16(this + 0x748) as i16 as u32;
    let chosen: u32;
    if field_748 == 3 {
        let global = read_u32(0x8042_9D5C);
        call3(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32, this as u32);
        let result_2 = call4(0x8019_7F00, global, 0x202, (stack + 0x10) as u32, 0);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if field_748 == 2 {
            let global_2 = read_u32(0x8042_9D5C);
            call3(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32, this as u32);
            let result_4 = call4(0x8019_7F00, global_2, 0x203, (stack + 8) as u32, 0);
            chosen_2 = result_4;
        } else {
            let global_3 = read_u32(0x8042_9D5C);
            call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
            let result_6 = call4(0x8019_7F00, global_3, 0x204, stack as u32, 0);
            chosen_2 = result_6;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7DC0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80064610_80ab7dc0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_FE44usize));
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
    method_call(0x122, (field_391 << 16) | 0x1000_0000, (stack + 0xC) as u32, 0, 0, global, fadds(f64::from(global), f64::from(field_ac)), field_b0, field_b4);
    let result_2 = call5(0x8006_4610, 0x122, (field_391 << 16) | 0x1100_0000, stack as u32, 0, 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB7F90` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_800b8700_80ab7f90(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_FE5Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_FE58usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_7f4d01b0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_FE50u32))) as usize);
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B2_FE60usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_FE64usize));
    write_u32(stack + 0x24, 0);
    let global_5 = read_f32(platform::rel(0x80B2_FE10usize));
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
    write_f32(stack + 0xC, fadds(f64::from(field_ac), f64::from(field_7f4d01b0)));
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 3);
    write_f32(stack + 0x1C, fadds(f64::from(field_ac), f64::from(field_7f4d01b0)));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_FDF0u32), global_4, global_3, global, fadds(f64::from(field_ac), f64::from(field_7f4d01b0)), fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB80C0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_800334f0_80ab80c0(arg3: u32) -> u32 {
    call1(0x8003_34F0, arg3);
    let result_2 = call1(0x8003_3650, arg3);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB8100` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab8100() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8110` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_8006ced0_80ab8110(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, (stack + 8) as u32, arg3);
    let result_2 = call1(0x8006_9530, arg5);
    let global = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (stack + 8) as u32);
    let result_4 = call4(0x8019_7F00, global, 0x173, stack as u32, result_2);
    result_4
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80AB8180` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80ab8180(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8190` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80034260_80ab8190(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FE10usize));
    let method_call = platform::guest_fn!(0x8003_4260, fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B5_6198u32), 0, global);
    let global_2 = read_f32(platform::rel(0x80B2_FE68usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_2 = method_call(arg3.wrapping_add(0x584), global_2);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB81E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab81e0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB81F0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80ab81f0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x201, stack as u32, 0);
    result_2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB82F0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80ab82f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x5F0) as u32) != 0 {
                write_u32(this + 0x5F0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5F0) as u32, 0x8032_9958);
                if ((this + 0x5F0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5F0) as u32, 0);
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

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AB83C0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn create_80ab83c0() -> u32 {
    let result = call1(0x8016_28C0, 0x5C0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_61D8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_61D8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        call1(0x800D_B130, result.wrapping_add(0x550));
    }
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8740` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80ab8740(this: usize) -> u32 {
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
    let field_102_2 = u32::from(read_u16(this + 0x102));
    write_u16(stack + 8, field_102_2 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let field_100_2 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100_2 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let field_104_2 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104_2 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8840` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800daed0_80ab8840(this: usize) -> u32 {
    let result = call1(0x800D_AED0, (this + 0x550) as u32);
    let result_2 = call1(0x8016_A5D0, result);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result_2 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB88A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab88a0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB88B0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_80ab88b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x550) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x550), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80AB8940` (`d_enemiesNP`), 288 bytes.
pub unsafe fn create_80ab8940() -> u32 {
    let result = call1(0x8016_28C0, 0x858);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_2414);
        call2(0x8006_9020, result.wrapping_add(0x524), 0x8030_2414);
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
        write_u16(result.wrapping_add(0x704) as usize, 0);
        write_u16(result.wrapping_add(0x706) as usize, 0);
        write_u32(result.wrapping_add(0x718) as usize, 0);
        write_u32(result.wrapping_add(0x71C) as usize, 0x8030_2738);
        write_u32(result.wrapping_add(0x720) as usize, result);
        call2(0x802D_7AA0, result.wrapping_add(0x724), 0x8030_2738);
        write_u32(result.wrapping_add(0x724) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x838) as usize, 0);
        write_u32(result.wrapping_add(0x83C) as usize, 0);
        write_u8(result.wrapping_add(0x840) as usize, 0);
        write_u8(result.wrapping_add(0x841) as usize, 0);
        write_u32(result.wrapping_add(0x844) as usize, 0);
        write_u32(result.wrapping_add(0x848) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_6498u32));
        write_u32(result.wrapping_add(0x84C) as usize, 0);
        write_u32(result.wrapping_add(0x854) as usize, 3);
    }
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80AB8B20` (`d_enemiesNP`), 164 bytes.
pub unsafe fn test_state_80ab8b20(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_FED0usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let global_2 = read_f32(platform::rel(0x80B2_FECCusize));
    let field_31c = read_f32(this + 0x31C);
    let field_318 = read_f32(this + 0x318);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    let global_3 = read_f32(platform::rel(0x80B2_FED4usize));
    if (fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(field_31c)) as f32))) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global_3)) {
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
/// - Address: `0x80AB8BD0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80ab8bd0(this: usize) -> f32 {
    let field_714 = u32::from(read_u8(this + 0x714));
    let global = read_f32(platform::rel(0x80B2_FEE0usize));
    let field_7f4d0128 = read_f32(((field_714 << 2).wrapping_add(platform::rel(0x80B2_FED8u32))) as usize);
    write_f32(this + 0xE8, field_7f4d0128);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4d0128
}

/// Stores to `+0x84C`.
///
/// # Original (untabled)
/// - Address: `0x80AB8C00` (`d_enemiesNP`), 40 bytes.
pub unsafe fn set_84c_80ab8c00(this: usize) -> u32 {
    let field_84c = read_u32(this + 0x84C);
    if (field_84c as i32) > 0 {
        write_u32(this + 0x84C, field_84c.wrapping_sub(1));
    }
    let field_84c_2 = read_u32(this + 0x84C);
    (0u32.wrapping_sub(field_84c_2) | field_84c_2) >> 31
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80AB8C30` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800b2ee0_80ab8c30(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 4);
    let field_7f4d0118 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_FEE8u32))) as usize);
    write_u32(this + 0x6E0, field_7f4d0118);
    result
}

/// Stores 3 fields, starting at `+0x6E4`.
///
/// # Original (untabled)
/// - Address: `0x80AB8C80` (`d_enemiesNP`), 60 bytes.
pub unsafe fn copy_into_6e4_80ab8c80(this: usize) {
    let field_6f4 = read_u32(this + 0x6F4);
    if field_6f4 != 0 {
        return;
    }
    let field_6e4 = read_u32(this + 0x6E4);
    write_u32(this + 0x6E4, field_6e4.wrapping_add(1) & 0x3F);
    if field_6e4.wrapping_add(1) & 0x3F != 0 {
        return;
    }
    let field_e8 = read_f32(this + 0xE8);
    let field_714 = u32::from(read_u8(this + 0x714));
    write_u8(this + 0x714, (field_714 ^ 1) as u8);
    write_f32(this + 0xE8, -field_e8);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8CC0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80ab8d50_80ab8cc0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_FEE0usize));
    let result = call1(platform::rel(0x80AB_8D50usize), this as u32);
    let chosen: f32;
    if result != 0 {
        let field_1384 = read_f32(result.wrapping_add(0x1384) as usize);
        chosen = field_1384;
    } else {
        chosen = global;
    }
    let result_2 = call1(platform::rel(0x80AB_8A60usize), this as u32);
    let field_7f4d0108 = read_f32(((result_2 << 2).wrapping_add(platform::rel(0x80B2_FEF8u32))) as usize);
    let field_7f4d0100 = read_u32(((result_2 << 2).wrapping_add(platform::rel(0x80B2_FF00u32))) as usize);
    write_f32(this + 0xE8, chosen);
    write_f32(this + 0xEC, field_7f4d0108);
    write_u32(this + 0x84C, field_7f4d0100);
    platform::rel(0x80B2_FF00u32)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB8D90` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80ab8f40_80ab8d90(arg3: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80AB_8F40usize), arg3);
    let chosen: u32;
    if result != 0 {
        call2(0x8016_F130, arg3.wrapping_add(0x5EC), (stack + 8) as u32);
        let field_104 = read_u16(result.wrapping_add(0x104) as usize) as i16 as u32;
        let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
        let result_3 = call1(platform::rel(0x80AB_8E30usize), arg3);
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
/// - Address: `0x80AB8EA0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80097c40_80ab8ea0(this: usize) -> u32 {
    call1(0x8009_7C40, this as u32);
    let result_2 = call1(platform::rel(0x80AB_8F40usize), this as u32);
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

/// Calls `0x80AB8F40`.
///
/// # Original (untabled)
/// - Address: `0x80AB8EF0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_80ab8f40_80ab8ef0(this: usize) -> u32 {
    let result = call1(platform::rel(0x80AB_8F40usize), this as u32);
    if result != 0 {
        write_u32(result.wrapping_add(0x420) as usize, 1);
        write_u32(this + 0x718, 0);
    }
    result
}

/// Calls `0x80AB8FE0`.
///
/// # Original (untabled)
/// - Address: `0x80AB8F90` (`d_enemiesNP`), 80 bytes.
pub unsafe fn call_80ab8fe0_80ab8f90(this: usize) -> u32 {
    let result = call1(platform::rel(0x80AB_8FE0usize), this as u32);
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB90C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab90c0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB90D0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8006cde0_80ab90d0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method_3 = read_u32(object_544 + 0x1C) as usize;
    call1(method_3, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x300) as usize;
    let result_4 = call1(method, this as u32);
    if result_4 == 0 {
        let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        if result_5 != 0 {
            let global = read_f32(platform::rel(0x80B2_FEE0usize));
            write_f32(this + 0xEC, global);
        }
        let result_6 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
        if result_6 != 0 {
            let field_b8 = read_f32(this + 0xB8);
            let field_bc = read_f32(this + 0xBC);
            let field_c0 = read_f32(this + 0xC0);
            write_f32(this + 0xAC, field_b8);
            write_f32(this + 0xB0, field_bc);
            write_f32(this + 0xB4, field_c0);
        }
    }
    let result_7 = call1(0x8016_9020, (this + 0x584) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80B7_5510u32));
        chosen = result_8;
    } else {
        let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
        let result_9 = method_call((this + 0x584) as u32);
        let global_2 = read_f32(platform::rel(0x80B2_FF0Cusize));
        let chosen_2: u32;
        if global_2 == result_9 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_3 + 0x2F8) as usize;
            let result_10 = call1(method_2, this as u32);
            chosen_2 = result_10;
        } else {
            chosen_2 = platform::rel(0x80B3_0000u32);
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB91E0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8023a0b0_80ab91e0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, arg3.wrapping_add(0x540), platform::rel(0x80B5_6470u32));
    write_u32(stack, result);
    call4(0x8016_51F0, arg3.wrapping_add(0x584), arg3.wrapping_add(0x544), stack as u32, 1);
    let global = read_f32(platform::rel(0x80B2_FEE0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x544), arg3.wrapping_add(0x584), global);
    let global_2 = read_f32(platform::rel(0x80B2_FF08usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call(arg3.wrapping_add(0x584), global_2);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB9260` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab9260() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB9270` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8006cde0_80ab9270(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    call1(method_2, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x300) as usize;
    let result_4 = call1(method, this as u32);
    let chosen: u32;
    if result_4 == 0 {
        let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
        if result_5 != 0 {
            let field_b8 = read_f32(this + 0xB8);
            let field_bc = read_f32(this + 0xBC);
            let field_c0 = read_f32(this + 0xC0);
            write_f32(this + 0xAC, field_b8);
            write_f32(this + 0xB0, field_bc);
            write_f32(this + 0xB4, field_c0);
        }
        let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        let chosen_2: u32;
        if result_6 != 0 {
            let global = read_f32(platform::rel(0x80B2_FF14usize));
            let global_2 = read_f32(platform::rel(0x80B2_FF10usize));
            let field_b0 = read_f32(this + 0xB0);
            let field_ac = read_f32(this + 0xAC);
            write_f32(stack + 0xC, field_ac);
            write_f32(stack + 0x10, field_b0);
            write_f32(stack + 0x14, global_2);
            write_f32(stack, global);
            write_f32(stack + 4, global);
            write_f32(stack + 8, global);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call(platform::rel(0x80B5_6478u32), 0, (stack + 0xC) as u32, 0, stack as u32, global_2, field_ac, field_b0);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_3, this as u32, platform::rel(0x80B7_5550u32));
            chosen_2 = result_8;
        } else {
            chosen_2 = result_6;
        }
        chosen = chosen_2;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB9380` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8023a0b0_80ab9380(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B5_6490u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80B2_FEE0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_FF18usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80B2_FEE0usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AB9410` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ab9410() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB9420` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8006cde0_80ab9420(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    call1(method_2, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80B2_FEE0usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call1(0x8016_9020, (this + 0x584) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x2F4) as usize;
        call1(method_3, this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let result_7 = call2(method, this as u32, 0x8035_2BB4);
        chosen = result_7;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AB94D0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80ab94d0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_FF1Cusize));
    global
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AB94E0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80ab94e0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_54D0u32));
    result
}

/// Writes fixed values, starting at `+0x850`.
///
/// # Original (untabled)
/// - Address: `0x80AB9500` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_850_80ab9500(this: usize) {
    write_u32(this + 0x850, 0);
}

/// Reads the field at `+0x6F4`.
///
/// # Original (untabled)
/// - Address: `0x80AB9510` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_6f4_80ab9510(this: usize) -> u32 {
    let field_6f4 = read_u32(this + 0x6F4);
    field_6f4.leading_zeros() >> 5
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AB9520` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_0_80ab9520(this: usize) {
    let global = read_f32(platform::rel(0x80B2_FEE0usize));
    write_f32(this, global);
    write_f32(this + 4, global);
    write_f32(this + 8, global);
}

/// Writes fixed values, starting at `+0x6DC`.
///
/// # Original (untabled)
/// - Address: `0x80AB9540` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6dc_80ab9540(this: usize) {
    write_u32(this + 0x6DC, 0x28);
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AB9550` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ab9550() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB9560` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80ab9560(this: usize, arg4: u32) {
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
/// - Address: `0x80AB9630` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80ab9630() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_67F0usize));
    let global_2 = read_u32(platform::rel(0x80B5_67F4usize));
    let global_3 = read_u32(platform::rel(0x80B5_67F8usize));
    let global_4 = read_u32(platform::rel(0x80B5_67FCusize));
    let global_5 = read_u32(platform::rel(0x80B5_6800usize));
    let global_6 = read_u32(platform::rel(0x80B5_6804usize));
    let global_7 = read_u32(platform::rel(0x80B5_6808usize));
    let global_8 = read_u32(platform::rel(0x80B5_680Cusize));
    let global_9 = read_u32(platform::rel(0x80B5_6810usize));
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
    method_call(platform::rel(0x80B7_54D0u32), platform::rel(0x80B5_685Cu32), platform::rel(0x80B5_6808u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_54D0usize), platform::rel(0x80B5_68D0u32));
    write_u32(platform::rel(0x80B7_54DCusize), local_68);
    write_u32(platform::rel(0x80B7_54E0usize), local_6c);
    write_u32(platform::rel(0x80B7_54E4usize), local_70);
    write_u32(platform::rel(0x80B7_54E8usize), local_5c);
    write_u32(platform::rel(0x80B7_54ECusize), local_60);
    write_u32(platform::rel(0x80B7_54F0usize), local_64);
    write_u32(platform::rel(0x80B7_54F4usize), local_50);
    write_u32(platform::rel(0x80B7_54F8usize), local_54);
    write_u32(platform::rel(0x80B7_54FCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_54D0u32), platform::rel(0x80AB_98B0u32), platform::rel(0x80B7_54C0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_6814usize));
    let global_11 = read_u32(platform::rel(0x80B5_6818usize));
    let global_12 = read_u32(platform::rel(0x80B5_681Cusize));
    let global_13 = read_u32(platform::rel(0x80B5_6820usize));
    let global_14 = read_u32(platform::rel(0x80B5_6824usize));
    let global_15 = read_u32(platform::rel(0x80B5_6828usize));
    let global_16 = read_u32(platform::rel(0x80B5_682Cusize));
    let global_17 = read_u32(platform::rel(0x80B5_6830usize));
    let global_18 = read_u32(platform::rel(0x80B5_6834usize));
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
    method_call(platform::rel(0x80B7_5510u32), platform::rel(0x80B5_6884u32), platform::rel(0x80B5_682Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_5510usize), platform::rel(0x80B5_68D0u32));
    write_u32(platform::rel(0x80B7_551Cusize), local_44);
    write_u32(platform::rel(0x80B7_5520usize), local_48);
    write_u32(platform::rel(0x80B7_5524usize), local_4c);
    write_u32(platform::rel(0x80B7_5528usize), local_38);
    write_u32(platform::rel(0x80B7_552Cusize), local_3c);
    write_u32(platform::rel(0x80B7_5530usize), local_40);
    write_u32(platform::rel(0x80B7_5534usize), local_2c);
    write_u32(platform::rel(0x80B7_5538usize), local_30);
    write_u32(platform::rel(0x80B7_553Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5510u32), platform::rel(0x80AB_98B0u32), platform::rel(0x80B7_5500u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_6838usize));
    let global_20 = read_u32(platform::rel(0x80B5_683Cusize));
    let global_21 = read_u32(platform::rel(0x80B5_6840usize));
    let global_22 = read_u32(platform::rel(0x80B5_6844usize));
    let global_23 = read_u32(platform::rel(0x80B5_6848usize));
    let global_24 = read_u32(platform::rel(0x80B5_684Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_6850usize));
    let global_26 = read_u32(platform::rel(0x80B5_6854usize));
    let global_27 = read_u32(platform::rel(0x80B5_6858usize));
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
    method_call(platform::rel(0x80B7_5550u32), platform::rel(0x80B5_68A8u32), platform::rel(0x80B5_6850u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5550usize), platform::rel(0x80B5_68D0u32));
    write_u32(platform::rel(0x80B7_555Cusize), local_20);
    write_u32(platform::rel(0x80B7_5560usize), local_24);
    write_u32(platform::rel(0x80B7_5564usize), local_28);
    write_u32(platform::rel(0x80B7_5568usize), local_14);
    write_u32(platform::rel(0x80B7_556Cusize), local_18);
    write_u32(platform::rel(0x80B7_5570usize), local_1c);
    write_u32(platform::rel(0x80B7_5574usize), global_19);
    write_u32(platform::rel(0x80B7_5578usize), local_c);
    write_u32(platform::rel(0x80B7_557Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_5550u32), platform::rel(0x80AB_98B0u32), platform::rel(0x80B7_5540u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AB9910` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ab9910(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AB99A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ab99a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABA1C0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_8007f810_80aba1c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x458), 0xFFFF_FFFF);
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
/// - Address: `0x80ABA260` (`d_enemiesNP`), 48 bytes.
pub unsafe fn create_80aba260() -> u32 {
    let result = call1(0x8016_28C0, 0x688);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x80AB_A290usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80ABA450` (`d_enemiesNP`), 136 bytes.
pub unsafe fn destroy_80aba450(arg3: u32, arg4: u32) {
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
/// - Address: `0x80ABA4E0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn destroy_80aba4e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80ABA550` (`d_enemiesNP`), 96 bytes.
pub unsafe fn destroy_80aba550(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x18) != 0 {
            call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80ABA730` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80aba730(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80ABA740` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_18_80aba740(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80ABA760` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_10_80aba760(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x10) as usize;
    call1(method, (this + 0x604) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80ABA790` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_10_80aba790(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80ABA7B0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80aba7b0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x584));
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABA7E0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_801c0bd0_80aba7e0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_5f0 = read_u32(this + 0x5F0);
    if field_5f0 != 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 0x1C, field_ac);
        write_f32(stack + 8, field_b0);
        write_f32(stack + 0x18, field_b4);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, field_104, field_ac, field_b0, field_b4);
        write_u16(stack, (field_104.wrapping_add(0x4000) as i16 as u32) as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABAAC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abaac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABAB30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abab30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABAB40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abab40() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80ABAE30` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_c_80abae30(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABAE50` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80abae50(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x38) as usize;
    let result = call1(method, this as u32);
    let chosen: u32;
    if result != 0 {
        let vtable_2 = read_u32(this) as usize;
        let method_3 = read_u32(vtable_2 + 0x34) as usize;
        let result_2 = call1(method_3, this as u32);
        chosen = result_2;
    } else {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_3 = read_u32(object_7c) as usize;
        let method_2 = read_u32(vtable_3 + 0x14) as usize;
        let result_3 = call1(method_2, object_7c as u32);
        chosen = result_3;
    }
    chosen
}

/// Reads the field at `+0x7C`.
///
/// # Original (untabled)
/// - Address: `0x80ABAEC0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn get_7c_80abaec0(this: usize) -> u32 {
    let field_7c = read_u32(this + 0x7C);
    ((((this + 0x40) as u32).wrapping_sub(field_7c)).leading_zeros()) >> 5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABAEE0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80abaee0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method_2 = read_u32(vtable + 0x38) as usize;
    let result = call1(method_2, this as u32);
    let chosen: u32;
    if result != 0 {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_2 = read_u32(object_7c) as usize;
        let method = read_u32(vtable_2 + 0x14) as usize;
        let result_2 = call1(method, object_7c as u32);
        write_u32(this + 0x7C, (this + 4) as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABAF40` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_28_80abaf40(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80ABAF60` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_2c_80abaf60(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABAF80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abaf80() -> u32 {
    1
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80ABAF90` (`d_enemiesNP`), 96 bytes.
pub unsafe fn call_slot_c_80abaf90(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80ABAFF0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80abaff0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABB000` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_28_80abb000(this: usize) -> u32 {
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
/// - Address: `0x80ABB020` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80abb020(this: usize) -> u32 {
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
/// - Address: `0x80ABB040` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_30_80abb040(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80ABB060` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_1c_80abb060(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x1C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80ABB080` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_18_80abb080(this: usize) -> u32 {
    write_u32(this + 0x7C, (this + 0x40) as u32);
    let object_40 = read_u32(this + 0x40) as usize;
    let method = read_u32(object_40 + 0x18) as usize;
    let result = call1(method, (this + 0x40) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80ABB0A0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_20_80abb0a0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80ABB0C0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_24_80abb0c0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x24) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABB0E0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80abb0e0(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x28) as usize;
    let result = call1(method, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80ABB0F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80abb0f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80ABB100` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_10_80abb100(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80ABB110` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80abb110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80ABB120` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80abb120(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80ABB130` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80abb130(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80ABB140` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_20_80abb140(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80ABB150` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_24_80abb150(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABB160` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80abb160(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80ABB170` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80abb170(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80ABB180` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80abb180(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABB430` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80abb430(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ABB4C0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn create_80abb4c0() -> u32 {
    let result = call1(0x8016_28C0, 0x6B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_7308u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_7308u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x550) as usize, platform::rel(0x80B5_75B8u32));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x558) as usize, platform::rel(0x80B5_75E8u32));
        write_u32(result.wrapping_add(0x55C) as usize, platform::rel(0x80B5_7600u32));
        write_u32(result.wrapping_add(0x560) as usize, result.wrapping_add(0x550));
        write_u32(result.wrapping_add(0x564) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x568), result.wrapping_add(0x554), result.wrapping_add(0x558), 0x8037_7A04);
        write_u32(result.wrapping_add(0x550) as usize, platform::rel(0x80B5_7588u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5C8), platform::rel(0x80B5_7588u32));
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80ABB5A0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80abb5a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABB6F0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80056370_80abb6f0(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_5b0 = read_f32(this + 0x5B0);
        let global = read_f32(platform::rel(0x80B2_FFB0usize));
        if field_5b0 > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_5b0);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_5b0);
        return result_2;
    }
    let field_5b0_2 = read_f32(this + 0x5B0);
    let global_2 = read_f32(platform::rel(0x80B2_FFB0usize));
    if field_5b0_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_5b0_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_5b0_2);
    result_4
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80ABB780` (`d_enemiesNP`), 72 bytes.
pub unsafe fn test_state_80abb780(this: usize, _arg4: u32, arg5: u32) -> u32 {
    if arg5 != 0 {
        let field_5b0 = read_f32(this + 0x5B0);
        let global = read_f32(platform::rel(0x80B2_FFB0usize));
        if !(field_5b0 > global) {
            return 0;
        }
        return 1;
    }
    let field_5b0_2 = read_f32(this + 0x5B0);
    let global_2 = read_f32(platform::rel(0x80B2_FFB0usize));
    if field_5b0_2 < global_2 {
        return 1;
    }
    0
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80ABBC20` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80abbc20(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x5C8));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABBC50` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abbc50() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABBC60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abbc60() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABBC70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abbc70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABBC80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abbc80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABBC90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abbc90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABBCA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abbca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABBCB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abbcb0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD00` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80abbd00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_10_80abbd10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD20` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80abbd20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD30` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80abbd30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD40` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80abbd40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80abbd50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD60` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80abbd60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80ABBD70` (`d_enemiesNP`), 96 bytes.
pub unsafe fn call_slot_c_80abbd70(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80ABBDD0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80abbdd0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80ABBDE0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_28_80abbde0(this: usize) -> u32 {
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
/// - Address: `0x80ABBE00` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80abbe00(this: usize) -> u32 {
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
/// - Address: `0x80ABBE20` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_30_80abbe20(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80ABBE40` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_20_80abbe40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80ABBE50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_24_80abbe50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABBE60` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_8007f810_80abbe60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x5C8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x550) != 0 {
            if arg3.wrapping_add(0x550) != 0 {
                if arg3.wrapping_add(0x550) != 0 {
                    if arg3.wrapping_add(0x568) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x568), 0);
                    }
                }
            }
        }
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80ABC310` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80abc310() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80B5_7060u32), platform::rel(0x80AB_C330u32), 0x40, 0xA);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80ABC330` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80abc330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABC3D0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80abc3d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ABC460` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80abc460(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABC6A0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_80abc770_80abc6a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80AB_C770usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_001Cusize));
    let global_2 = read_f32(0x8042_BB08);
    let global_3 = read_f32(platform::rel(0x80B3_0014usize));
    let global_4 = read_f32(0x8042_BB0C);
    let global_5 = read_f32(platform::rel(0x80B3_0010usize));
    let global_6 = read_f32(platform::rel(0x80B3_0018usize));
    write_f32(stack, global_4);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_6);
    write_f32(this + 0x338, global_4);
    write_f32(this + 0x33C, global_4);
    write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 0, 7, 7, global_6, global_5, fadds(f64::from(global_3), f64::from(global_2)), global_4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_3 = call2(method, this as u32, platform::rel(0x80B7_5698u32));
    result_3
}

/// Calls `0x80ABC9A0`.
///
/// # Original (untabled)
/// - Address: `0x80ABC9B0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn call_80abc9a0_80abc9b0(this: usize) -> u32 {
    let result = call1(platform::rel(0x80AB_C9A0usize), this as u32);
    if result != 0 {
        let field_820 = read_u32(this + 0x820);
        let field_614 = u32::from(read_u16(result.wrapping_add(0x614) as usize));
        write_u16(result.wrapping_add(0x614) as usize, (field_614 | ((1u32.checked_shl(field_820 & 63).unwrap_or(0)) & 0xFFFF)) as u16);
        let field_390 = u32::from(read_u8(this + 0x390));
        if field_390 != 0 {
            let field_820_2 = read_u32(this + 0x820);
            let field_616 = u32::from(read_u16(result.wrapping_add(0x616) as usize));
            write_u16(result.wrapping_add(0x616) as usize, (field_616 | ((1u32.checked_shl(field_820_2 & 63).unwrap_or(0)) & 0xFFFF)) as u16);
        }
    }
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABCC00` (`d_enemiesNP`), 360 bytes.
pub unsafe fn step_through_8015f9f0_80abcc00(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x734) as u32) != 0 {
            if ((this + 0x7A0) as u32) != 0 {
                if ((this + 0x7A0) as u32) != 0 {
                    if ((this + 0x7E0) as u32) != 0 {
                        if ((this + 0x7E0) as u32) != 0 {
                            if ((this + 0x7F8) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x7F8) as u32, 0);
                            }
                        }
                    }
                    if ((this + 0x7A4) as u32) != 0 {
                        if ((this + 0x7A4) as u32) != 0 {
                            if ((this + 0x7BC) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x7BC) as u32, 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, (this + 0x734) as u32, platform::rel(0x80A0_0240u32), 8, 7);
        }
        if ((this + 0x72C) as u32) != 0 {
            let field_72c = read_u32(this + 0x72C);
            if field_72c != 0 {
                let chosen: u32;
                if field_72c.wrapping_add(0x64) != 0 {
                    chosen = field_72c;
                } else {
                    chosen = field_72c.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_72c.wrapping_add(0x64), (this + 0x72C) as u32, chosen);
            }
        }
        if (this as u32) != 0 {
            if ((this + 0x5F4) as u32) != 0 {
                write_u32(this + 0x5F4, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5F4) as u32, 0x8032_9958);
                if ((this + 0x5F4) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5F4) as u32, 0);
                }
            }
            call2(0x8016_5E70, (this + 0x5BC) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80ABCD70` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80abcd70() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_7A18usize));
    let global_2 = read_u32(platform::rel(0x80B5_7A24usize));
    let global_3 = read_u32(platform::rel(0x80B5_7A1Cusize));
    let global_4 = read_u32(platform::rel(0x80B5_7A20usize));
    let global_5 = read_u32(platform::rel(0x80B5_7A28usize));
    let global_6 = read_u32(platform::rel(0x80B5_7A2Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_7A30usize));
    let global_8 = read_u32(platform::rel(0x80B5_7A34usize));
    let global_9 = read_u32(platform::rel(0x80B5_7A38usize));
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
    method_call(platform::rel(0x80B7_5698u32), platform::rel(0x80B5_7A3Cu32), platform::rel(0x80B5_7A30u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5698usize), platform::rel(0x80B5_7A60u32));
    write_u32(platform::rel(0x80B7_56A4usize), local_20);
    write_u32(platform::rel(0x80B7_56A8usize), local_24);
    write_u32(platform::rel(0x80B7_56ACusize), local_28);
    write_u32(platform::rel(0x80B7_56B0usize), local_14);
    write_u32(platform::rel(0x80B7_56B4usize), local_18);
    write_u32(platform::rel(0x80B7_56B8usize), local_1c);
    write_u32(platform::rel(0x80B7_56BCusize), local_8);
    write_u32(platform::rel(0x80B7_56C0usize), local_c);
    write_u32(platform::rel(0x80B7_56C4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_5698u32), platform::rel(0x80AB_CE80u32), platform::rel(0x80B7_5688u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABCEE0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80abcee0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ABCF70` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80abcf70(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80ABD050` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80abd050(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABD080` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abd080() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABD090` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abd090() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABD0A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abd0a0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABD0B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abd0b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD0C0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80abd0c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80ABD120` (`d_enemiesNP`), 324 bytes.
pub unsafe fn create_80abd120() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_4938);
        call2(0x8006_9020, result.wrapping_add(0x524), 0x8030_4938);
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
        call1(0x802D_7AA0, result.wrapping_add(0x5F8));
        write_u32(result.wrapping_add(0x5F8) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x70C) as usize, 0);
        write_u32(result.wrapping_add(0x710) as usize, 0);
        write_u8(result.wrapping_add(0x714) as usize, 0);
        write_u8(result.wrapping_add(0x715) as usize, 0);
        write_u32(result.wrapping_add(0x718) as usize, 0);
        write_u32(result.wrapping_add(0x71C) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x720));
        write_u32(result.wrapping_add(0x834) as usize, 0);
        write_u32(result.wrapping_add(0x838) as usize, 0);
        write_u8(result.wrapping_add(0x83C) as usize, 0);
        write_u8(result.wrapping_add(0x83D) as usize, 0);
        write_u32(result.wrapping_add(0x840) as usize, 0);
        write_u32(result.wrapping_add(0x844) as usize, 0);
        write_u32(result.wrapping_add(0x720) as usize, 0x8032_989C);
        let object_720 = read_u32(result.wrapping_add(0x720) as usize) as usize;
        let method = read_u32(object_720 + 0x98) as usize;
        call2(method, result.wrapping_add(0x720), 0x8032_989C);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_7D38u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD270` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_8006d090_80abd270(this: usize) -> u32 {
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_0074u32), 0, platform::rel(0x80B3_0080u32));
    let field_391 = u32::from(read_u8(this + 0x391));
    let global = read_f32(platform::rel(0x80B3_0098usize));
    let global_2 = read_f32(platform::rel(0x80B3_009Cusize));
    let global_3 = read_f32(platform::rel(0x80B3_00A4usize));
    let global_4 = read_f32(platform::rel(0x80B3_00A8usize));
    let global_5 = read_f32(platform::rel(0x80B3_00A0usize));
    let field_7fbd44e0 = read_f32(((field_391 << 2).wrapping_sub(0x7FBD_44E0)) as usize);
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_5);
    write_f32(this + 0x170, global_2);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_f32(this + 0xB4, field_7fbd44e0);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    write_u8(this + 0x36D, 2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, 0x8035_34EC, 0x8042_BB20, field_391 << 2, field_7fbd44e0, global_3, global_5, global_2, global);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD350` (`d_enemiesNP`), 352 bytes.
pub unsafe fn step_through_800b8700_80abd350(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_00ACusize));
    let field_348 = u32::from(read_u8(this + 0x348));
    write_f32(stack + 0xC, global);
    write_f32(stack + 0x10, global);
    write_f32(stack + 0x14, global);
    if field_348 == 1 {
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B3_00B0usize));
        let field_ac = read_f32(this + 0xAC);
        let global_3 = read_f32(platform::rel(0x80B3_00B4usize));
        let field_b4 = read_f32(this + 0xB4);
        write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_2)));
        write_f32(stack, fsubs(f64::from(field_ac), f64::from(global_3)));
        write_f32(stack + 8, field_b4);
    } else {
        let field_b0_2 = read_f32(this + 0xB0);
        let global_4 = read_f32(platform::rel(0x80B3_00B0usize));
        let global_5 = read_f32(platform::rel(0x80B3_00B4usize));
        let field_ac_2 = read_f32(this + 0xAC);
        let field_b4_2 = read_f32(this + 0xB4);
        write_f32(stack + 4, fsubs(f64::from(field_b0_2), f64::from(global_4)));
        write_f32(stack, fadds(f64::from(global_5), f64::from(field_ac_2)));
        write_f32(stack + 8, field_b4_2);
    }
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
    let global_6 = read_f32(platform::rel(0x80B3_0098usize));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_0070u32), local_10, local_c, local_8, local_1c, local_18, local_14);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80ABD4B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn set_e8_80abd4b0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4cff70 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0090u32))) as usize);
    write_f32(this + 0xE8, field_7f4cff70);
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD4D0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_80095d30_80abd4d0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c != 1 {
        chosen = 0;
    } else {
        let field_2d = u32::from(read_u8(arg5 + 0x2D));
        let chosen_2: u32;
        if field_2d == 0xB {
            chosen_2 = 0;
        } else {
            let chosen_3: u32;
            if field_2d == 0xF {
                chosen_3 = 1;
            } else {
                let field_1090 = read_u32(object_4 + 0x1090);
                let chosen_4: u32;
                if field_1090 != 3 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method = read_u32(object_60 + 0x108) as usize;
                    let result = call4(method, this as u32, arg4, arg5 as u32, object_4 as u32);
                    if result == 0 {
                        let result_2 = call3(0x8009_5D30, this as u32, arg4, arg5 as u32);
                        return result_2;
                    }
                    chosen_4 = 1;
                } else {
                    let result_3 = call4(0x8009_5D30, this as u32, arg4, arg5 as u32, object_4 as u32);
                    chosen_4 = result_3;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABD590` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abd590() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80ABD5A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80abd5a0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80ABD5B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80abd5b0() -> u32 {
    0
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD5C0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_virtual_80abd5c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, 0x8035_352C);
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, 0x8035_352C);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD650` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_8016d4b0_80abd650(this: usize, arg4: u32) {
    if (this as u32) != 0 {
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABD7E0` (`d_enemiesNP`), 360 bytes.
pub unsafe fn step_through_80abd950_80abd7e0(this: usize) -> u32 {
    call1(platform::rel(0x80AB_D950usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_00ECusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global_2 = read_f32(platform::rel(0x80B3_00FCusize));
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B3_00F0usize));
    let global_4 = read_f32(platform::rel(0x80B3_00F4usize));
    let field_7fbd3e5c = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    let global_5 = read_f32(platform::rel(0x80B3_00F8usize));
    let field_ac = read_f32(this + 0xAC);
    write_u8(this + 0x348, result_2 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_f32(this + 0xB4, global_3);
    write_f32(this + 0xD0, global_4);
    write_f32(this + 0xD4, global_5);
    write_f32(this + 0xD8, global_4);
    write_f32(this + 0xB0, fadds(f64::from(global_2), f64::from(field_b0)));
    write_f32(this + 0x5FC, field_ac);
    write_f32(this + 0x600, fadds(f64::from(global_2), f64::from(field_b0)));
    write_f32(this + 0x604, global_3);
    write_u8(this + 0x36D, 2);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 0, 1, 1, fadds(f64::from(global_2), f64::from(field_b0)), global_5, global_4, global_3);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_00C8u32));
    call1(platform::rel(0x80AB_DB70usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_56D8u32));
    let global_6 = read_f32(platform::rel(0x80B3_0104usize));
    let global_7 = read_f32(platform::rel(0x80B3_010Cusize));
    let global_8 = read_f32(platform::rel(0x80B3_0108usize));
    let global_9 = read_f32(platform::rel(0x80B3_0100usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x608) as u32, this as u32, platform::rel(0x80AB_DD40u32), 0, 0, 3, field_38f, (this + 0xDC) as u32, -((f64::from(global_6) * f64::from(global_7)) as f32), fadds(f64::from(global_9), f64::from((f64::from(global_8) * f64::from(global_7)) as f32)), (f64::from(global_6) * f64::from(global_7)) as f32, fsubs(f64::from(global_9), f64::from((f64::from(global_8) * f64::from(global_7)) as f32)));
    write_u32(this + 0x6FC, 2);
    write_u8(this + 0x524, 0);
    write_u8(this + 0x525, 0);
    write_u8(this + 0x704, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABDA40` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80abda40(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABDA90` (`d_enemiesNP`), 60 bytes.
pub unsafe fn step_through_80abdb70_80abda90(arg3: u32) -> u32 {
    call1(platform::rel(0x80AB_DB70usize), arg3);
    call1(platform::rel(0x80AB_DCC0usize), arg3);
    let result_3 = call1(platform::rel(0x80AB_DC50usize), arg3);
    result_3
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80ABDAD0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80abdad0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x14) as usize;
    call1(method, (this + 0x548) as u32);
    1
}

/// Writes fixed values, starting at `+0x525`.
///
/// # Original (untabled)
/// - Address: `0x80ABDD40` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_525_80abdd40(this: usize) {
    write_u8(this + 0x525, 1);
}

/// Calls `0x80095240`.
///
/// # Original (untabled)
/// - Address: `0x80ABDD50` (`d_enemiesNP`), 104 bytes.
pub unsafe fn call_80095240_80abdd50(this: usize) -> u32 {
    let result = call1(0x8009_5240, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_525 = u32::from(read_u8(this + 0x525));
        if field_525 != 0 {
            write_u8(this + 0x524, 1);
        } else {
            write_u8(this + 0x524, 0);
        }
        write_u8(this + 0x525, 0);
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABDE30` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800964a0_80abde30(arg3: u32, arg4: u32, arg5: usize) -> u32 {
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
            let global = read_f32(platform::rel(0x80B3_00F4usize));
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABE830` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abe830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABE980` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abe980() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABEB80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abeb80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABED60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abed60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABEF80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abef80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ABF190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80abf190() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF360` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_8023a0b0_80abf360(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80B5_80ECu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x588) as u32, (this + 0x548) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_00ECusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x588) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B3_00F4usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x588) as u32, global_2);
    call1(0x800A_1470, this as u32);
    let field_414 = read_f32(this + 0x414);
    let global_3 = read_f32(platform::rel(0x80B3_0108usize));
    let global_4 = read_f32(platform::rel(0x80B3_00F4usize));
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x80AB_E0B0usize), fn(u32, f32, f32) -> u32);
    let result_6 = method_call(this as u32, global_3, field_414);
    write_u32(this + 0x700, result_6);
    call1(platform::rel(0x80AB_E2D0usize), this as u32);
    let result_8 = call1(0x8007_F950, (this + 0x608) as u32);
    result_8
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80ABF420` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80abf420(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF430` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80abf430(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF480` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_8023a0b0_80abf480(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80B5_80ECu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x588) as u32, (this + 0x548) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_00ECusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x588) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B3_00F4usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x588) as u32, global_2);
    let field_414 = read_f32(this + 0x414);
    let global_3 = read_f32(platform::rel(0x80B3_0108usize));
    let global_4 = read_f32(platform::rel(0x80B3_00F4usize));
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x80AB_E0B0usize), fn(u32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, global_3, field_414);
    write_u32(this + 0x700, result_5);
    call1(platform::rel(0x80AB_E320usize), this as u32);
    call1(0x8007_F950, (this + 0x608) as u32);
    let result_8 = call1(0x800A_16A0, this as u32);
    result_8
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80ABF540` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80abf540(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF550` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80abf550(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF5A0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80abe4a0_80abf5a0(this: usize) -> u32 {
    let field_704 = u32::from(read_u8(this + 0x704));
    if field_704 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        call3(platform::rel(0x80AB_E4A0usize), this as u32, (0u32.wrapping_sub(field_348) | field_348) >> 31, 0);
    }
    call1(0x8007_F950, (this + 0x608) as u32);
    let result_3 = call1(0x800A_81C0, this as u32);
    result_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF600` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80162d00_80abf600(this: usize) -> u32 {
    let field_704 = u32::from(read_u8(this + 0x704));
    if field_704 != 0 {
        let field_5f0 = read_u32(this + 0x5F0);
        let result = call1(0x8016_2D00, field_5f0);
        if result != 0 {
            call1(0x8016_2510, result);
        }
    }
    let result_3 = call1(0x800A_81D0, this as u32);
    result_3
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF6B0` (`d_enemiesNP`), 472 bytes.
pub unsafe fn step_through_800b8700_80abf6b0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_00ECusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let object_708 = read_u32(this + 0x708) as usize;
    let global_2 = read_f32(platform::rel(0x80B3_016Cusize));
    let vtable = read_u32(object_708) as usize;
    write_f32(stack + 0xC, field_ac);
    let method = read_u32(vtable + 0x14) as usize;
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, fadds(f64::from(global), f64::from(field_b4)));
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(object_708 as u32, platform::rel(0x80B7_57D8u32), field_b0, fadds(f64::from(global), f64::from(field_b4)), global, field_ac);
    if result != 0 {
        let field_704 = u32::from(read_u8(this + 0x704));
        if field_704 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            let global_3 = read_f32(platform::rel(0x80B3_0170usize));
            let global_4 = read_f32(platform::rel(0x80B3_0174usize));
            let global_5 = read_f32(platform::rel(0x80B3_016Cusize));
            write_f32(stack, global_3);
            write_f32(stack + 4, global_4);
            write_f32(stack + 8, global_5);
            if field_348 != 0 {
                let local_14 = read_f32(stack + 0xC);
                let global_6 = read_f32(platform::rel(0x80B3_0124usize));
                write_f32(stack + 0xC, fadds(f64::from(local_14), f64::from(global_6)));
                write_u32(stack + 0x1C, 0);
                let local_14_2 = read_f32(stack + 0xC);
                write_u32(stack + 0x20, 0);
                let local_18 = read_f32(stack + 0x10);
                write_u32(stack + 0x24, 0);
                let local_1c = read_f32(stack + 0x14);
                write_u32(stack + 0x28, 0);
                let local_8 = read_f32(stack);
                write_u32(stack + 0x2C, 0);
                let local_c = read_f32(stack + 4);
                write_u32(stack + 0x30, 0);
                let local_10 = read_f32(stack + 8);
                write_u32(stack + 0x34, 0);
                let global_7 = read_f32(platform::rel(0x80B3_00F4usize));
                write_u32(stack + 0x38, 0);
                write_u32(stack + 0x3C, 0);
                write_u32(stack + 0x40, 0);
                write_u32(stack + 0x44, 0);
                write_u32(stack + 0x48, 0);
                write_u32(stack + 0x4C, 0);
                write_u32(stack + 0x50, 0);
                write_u32(stack + 0x18, 0x1000);
                write_f32(stack + 0x1C, local_14_2);
                write_f32(stack + 0x20, local_18);
                write_f32(stack + 0x24, local_1c);
                write_f32(stack + 0x28, local_8);
                write_f32(stack + 0x2C, local_c);
                write_f32(stack + 0x30, local_10);
                write_f32(stack + 0x34, global_7);
                write_f32(stack + 0x38, global_7);
                write_f32(stack + 0x3C, global_7);
                write_f32(stack + 0x40, global_7);
                write_f32(stack + 0x44, global_7);
                write_f32(stack + 0x48, global_7);
                write_f32(stack + 0x4C, global_7);
                write_f32(stack + 0x50, global_7);
                let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
                let result_2 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, local_1c, local_18, local_14_2, local_10, local_c, local_8);
                call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
                return result_2;
            }
            let local_14_3 = read_f32(stack + 0xC);
            let global_8 = read_f32(platform::rel(0x80B3_0124usize));
            write_f32(stack + 0xC, fsubs(f64::from(local_14_3), f64::from(global_8)));
            write_u32(stack + 0x1C, 0);
            let local_14_4 = read_f32(stack + 0xC);
            write_u32(stack + 0x20, 0);
            let local_18_2 = read_f32(stack + 0x10);
            write_u32(stack + 0x24, 0);
            let local_1c_2 = read_f32(stack + 0x14);
            write_u32(stack + 0x28, 0);
            let local_8_2 = read_f32(stack);
            write_u32(stack + 0x2C, 0);
            let local_c_2 = read_f32(stack + 4);
            write_u32(stack + 0x30, 0);
            let local_10_2 = read_f32(stack + 8);
            write_u32(stack + 0x34, 0);
            let global_9 = read_f32(platform::rel(0x80B3_00F4usize));
            write_u32(stack + 0x38, 0);
            write_u32(stack + 0x3C, 0);
            write_u32(stack + 0x40, 0);
            write_u32(stack + 0x44, 0);
            write_u32(stack + 0x48, 0);
            write_u32(stack + 0x4C, 0);
            write_u32(stack + 0x50, 0);
            write_u32(stack + 0x18, 0x1000);
            write_f32(stack + 0x1C, local_14_4);
            write_f32(stack + 0x20, local_18_2);
            write_f32(stack + 0x24, local_1c_2);
            write_f32(stack + 0x28, local_8_2);
            write_f32(stack + 0x2C, local_c_2);
            write_f32(stack + 0x30, local_10_2);
            write_f32(stack + 0x34, global_9);
            write_f32(stack + 0x38, global_9);
            write_f32(stack + 0x3C, global_9);
            write_f32(stack + 0x40, global_9);
            write_f32(stack + 0x44, global_9);
            write_f32(stack + 0x48, global_9);
            write_f32(stack + 0x4C, global_9);
            write_f32(stack + 0x50, global_9);
            let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
            let result_4 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, local_1c_2, local_18_2, local_14_4, local_10_2, local_c_2, local_8_2);
            call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
            return result_4;
        }
        let global_10 = read_f32(platform::rel(0x80B3_0178usize));
        let global_11 = read_f32(platform::rel(0x80B3_017Cusize));
        let global_12 = read_f32(platform::rel(0x80B3_0120usize));
        write_f32(stack, global_10);
        write_f32(stack + 4, global_11);
        write_f32(stack + 8, global_12);
    } else {
        let global_13 = read_f32(platform::rel(0x80B3_0178usize));
        let global_14 = read_f32(platform::rel(0x80B3_017Cusize));
        let global_15 = read_f32(platform::rel(0x80B3_0120usize));
        write_f32(stack, global_13);
        write_f32(stack + 4, global_14);
        write_f32(stack + 8, global_15);
    }
    write_u32(stack + 0x1C, 0);
    let local_14_5 = read_f32(stack + 0xC);
    write_u32(stack + 0x20, 0);
    let local_18_3 = read_f32(stack + 0x10);
    write_u32(stack + 0x24, 0);
    let local_1c_3 = read_f32(stack + 0x14);
    write_u32(stack + 0x28, 0);
    let local_8_3 = read_f32(stack);
    write_u32(stack + 0x2C, 0);
    let local_c_3 = read_f32(stack + 4);
    write_u32(stack + 0x30, 0);
    let local_10_3 = read_f32(stack + 8);
    write_u32(stack + 0x34, 0);
    let global_16 = read_f32(platform::rel(0x80B3_00F4usize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0x1000);
    write_f32(stack + 0x1C, local_14_5);
    write_f32(stack + 0x20, local_18_3);
    write_f32(stack + 0x24, local_1c_3);
    write_f32(stack + 0x28, local_8_3);
    write_f32(stack + 0x2C, local_c_3);
    write_f32(stack + 0x30, local_10_3);
    write_f32(stack + 0x34, global_16);
    write_f32(stack + 0x38, global_16);
    write_f32(stack + 0x3C, global_16);
    write_f32(stack + 0x40, global_16);
    write_f32(stack + 0x44, global_16);
    write_f32(stack + 0x48, global_16);
    write_f32(stack + 0x4C, global_16);
    write_f32(stack + 0x50, global_16);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_6 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, local_1c_3, local_18_3, local_14_5, local_10_3, local_c_3, local_8_3);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result_6
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF890` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_800a0a30_80abf890(this: usize, arg4: u32, arg5: u32) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    write_u32(this + 0x708, result);
    call3(0x800A_0A30, this as u32, arg4, arg5);
    1
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80ABF900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7e90_80abf900(arg3: u32) -> u32 {
    let result = call1(0x800A_7E90, arg3);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80ABF910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80abf910(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABF920` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80abe4a0_80abf920(this: usize) -> u32 {
    let object_708 = read_u32(this + 0x708) as usize;
    let vtable = read_u32(object_708) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call2(method, object_708 as u32, platform::rel(0x80B7_57D8u32));
    if result != 0 {
        let field_704 = u32::from(read_u8(this + 0x704));
        if field_704 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            call3(platform::rel(0x80AB_E4A0usize), this as u32, (0u32.wrapping_sub(field_348) | field_348) >> 31, 0);
        }
    }
    let result_3 = call1(0x800A_7F40, this as u32);
    result_3
}

/// Calls `0x800A0C70`.
///
/// # Original (untabled)
/// - Address: `0x80ABF9A0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800a0c70_80abf9a0(this: usize) -> u32 {
    call1(0x800A_0C70, this as u32);
    let global = read_f32(platform::rel(0x80B3_00F4usize));
    let global_2 = read_f32(platform::rel(0x80B3_0108usize));
    write_f32(this + 0x414, global);
    write_f32(this + 0x418, global_2);
    platform::rel(0x80B3_0000u32)
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ABF9F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80abf9f0() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ABFA00` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_8007f810_80abfa00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x608), 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC0380` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80ac0460_80ac0380(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AC_0460usize), field_30);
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
/// - Address: `0x80AC05D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ac05d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AC0700` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80ac0700(this: usize) {
    write_u32(this, 0);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC09D0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_80ac0a90_80ac09d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80AC_0A90usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_0190usize));
    let global_2 = read_f32(0x8042_BB08);
    let global_3 = read_f32(platform::rel(0x80B3_01CCusize));
    let global_4 = read_f32(0x8042_BB0C);
    let global_5 = read_f32(platform::rel(0x80B3_01C8usize));
    write_f32(this + 0xB4, global);
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    write_f32(stack, global_4);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x338, global_4);
    write_f32(this + 0x33C, global_4);
    write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_2)));
    write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_2)));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_0D60usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, global_5, global_4, global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_01A4u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC0B40` (`d_enemiesNP`), 60 bytes.
pub unsafe fn step_through_80ac0e00_80ac0b40(arg3: u32) -> u32 {
    call1(platform::rel(0x80AC_0E00usize), arg3);
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC0B80` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_80064af0_80ac0b80(this: usize) -> u32 {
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
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC0C70` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_80ac0d90_80ac0c70(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_ac = read_f32(object_4 + 0xAC);
    let field_ac_2 = read_f32(object_4_2 + 0xAC);
    let field_b4 = read_f32(object_4_2 + 0xB4);
    let field_b0 = read_f32(object_4_2 + 0xB0);
    let field_b4_2 = read_f32(object_4 + 0xB4);
    let field_b0_2 = read_f32(object_4 + 0xB0);
    write_f32(stack + 0xC, field_ac_2);
    let global = read_f32(platform::rel(0x80B3_01D0usize));
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0_2);
    write_f32(stack + 8, field_b4_2);
    let chosen: u32;
    if (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs() <= global {
        let global_2 = read_f32(platform::rel(0x80B3_01D4usize));
        let chosen_2: u32;
        if field_b0_2 > fadds(f64::from(global_2), f64::from(field_b0)) {
            let field_38c = u32::from(read_u8(object_4 + 0x38C));
            if field_38c != 1 {
                if field_38c != 2 {
                    let chosen_3: u32;
                    if 1 != 0 {
                        let method_call = platform::guest_fn!(platform::rel(0x80AC_0D90usize), fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
                        let result = method_call(object_4_2 as u32, object_4 as u32, field_b4, field_b0, (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs(), field_b4_2, field_b0_2, field_ac, (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs());
                        let chosen_4: u32;
                        if result != 0 {
                            let result_2 = call2(platform::rel(0x80AC_0DD0usize), object_4_2 as u32, object_4 as u32);
                            chosen_4 = result_2;
                        } else {
                            chosen_4 = result;
                        }
                        chosen_3 = chosen_4;
                    } else {
                        chosen_3 = 1;
                    }
                    return chosen_3;
                }
            }
            let field_ec = read_f32(object_4 + 0xEC);
            let global_3 = read_f32(platform::rel(0x80B3_0190usize));
            let chosen_5: u32;
            if field_ec > global_3 {
                chosen_5 = 0;
            } else {
                chosen_5 = 1;
            }
            let chosen_6: u32;
            if chosen_5 != 0 {
                let method_call = platform::guest_fn!(platform::rel(0x80AC_0D90usize), fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
                let result_3 = method_call(object_4_2 as u32, object_4 as u32, field_ec, field_b0, (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs(), field_b4_2, field_b0_2, field_ac, (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs());
                let chosen_7: u32;
                if result_3 != 0 {
                    let result_4 = call2(platform::rel(0x80AC_0DD0usize), object_4_2 as u32, object_4 as u32);
                    chosen_7 = result_4;
                } else {
                    chosen_7 = result_3;
                }
                chosen_6 = chosen_7;
            } else {
                chosen_6 = chosen_5;
            }
            chosen_2 = chosen_6;
        } else {
            chosen_2 = this as u32;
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
/// - Address: `0x80AC0F30` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_802dca98_80ac0f30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x550), platform::rel(0x80AC_0710u32), 0xC, 0xC);
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80AC0FC0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80ac0fc0() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_89D0u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AC1010` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80ac1010() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_89D0u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AC1060` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80ac1060() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_89D0u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AC10B0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80ac10b0() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_89D0u32));
    }
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AC13F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ac13f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AC1400` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ac1400() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC1410` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80ac1410(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AC1470` (`d_enemiesNP`), 184 bytes.
pub unsafe fn create_80ac1470() -> u32 {
    let result = call1(0x8016_28C0, 0x600);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_8D28u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B5_8D28u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_8D10, result.wrapping_add(0x588));
        write_u32(result.wrapping_add(0x588) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5CC), platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC1530` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_800b8700_80ac1530(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_5fc = u32::from(read_u8(this + 0x5FC));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack, field_ac);
    let field_7f4a7394 = read_f32(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C6Cu32)) as usize);
    write_u32(stack + 0x10, 0);
    let field_7f4a738b = u32::from(read_u8(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C75u32)) as usize));
    write_u32(stack + 0x18, 0);
    let field_7f4a7398 = read_f32(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C68u32)) as usize);
    write_u32(stack + 0x14, 0);
    let field_7f4a739c = read_f32(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C64u32)) as usize);
    write_u32(stack + 0x24, 0);
    let field_7f4a73a0 = read_f32(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C60u32)) as usize);
    write_u32(stack + 0x20, 0);
    let global = read_f32(platform::rel(0x80B3_027Cusize));
    write_u32(stack + 0x1C, 0);
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_7f4a7394)));
    write_f32(stack + 8, field_b4);
    write_u32(stack + 0xC, field_7f4a738b);
    write_f32(stack + 0x10, field_ac);
    write_f32(stack + 0x14, fadds(f64::from(field_b0), f64::from(field_7f4a7394)));
    write_f32(stack + 0x18, field_b4);
    write_f32(stack + 0x1C, field_7f4a73a0);
    write_f32(stack + 0x20, field_7f4a739c);
    write_f32(stack + 0x24, field_7f4a7398);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x3C, global);
    write_f32(stack + 0x40, global);
    write_f32(stack + 0x44, global);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0xC) as u32, 1, platform::rel(0x80B3_0000u32), 0, field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C60u32)), fadds(f64::from(field_b0), f64::from(field_7f4a7394)), field_ac, field_b4, field_7f4a7398, field_7f4a739c, field_7f4a73a0);
    call4(0x802D_CA98, (stack + 0xC) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC1650` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80168fe0_80ac1650(this: usize) -> u32 {
    let field_5fc = u32::from(read_u8(this + 0x5FC));
    let field_7f4a738c = u32::from(read_u8(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C74u32)) as usize));
    let chosen: u32;
    if field_7f4a738c != 0 {
        let field_7f4a7390 = read_f32(field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C70u32)) as usize);
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x588) as u32, field_5fc.wrapping_mul(0x18).wrapping_add(platform::rel(0x80B5_8C60u32)), field_7f4a7390);
        let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
        let result_2 = method_call((this + 0x5C0) as u32, 0, field_7f4a7390);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC2030` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80ac16d0_80ac2030(this: usize) -> u32 {
    call2(platform::rel(0x80AC_16D0usize), this as u32, 0);
    let global = read_f32(platform::rel(0x80B3_027Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_02DCusize));
    let global_3 = read_f32(platform::rel(0x80B3_02E8usize));
    let global_4 = read_f32(platform::rel(0x80B3_02E0usize));
    let global_5 = read_f32(platform::rel(0x80B3_02E4usize));
    let global_6 = read_f32(platform::rel(0x80B3_02ECusize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_6);
    write_f32(this + 0xD8, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_023Cu32), platform::rel(0x80B3_0230u32), platform::rel(0x80B3_0248u32), global_3, global_5, global_4, global, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x238, field_ac);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_0254u32));
    let result_4 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_4 as u8);
    call1(platform::rel(0x80AC_1AE0usize), this as u32);
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x5FA, 0x28);
    let field_7f4cfdd4 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_022Cu32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7f4cfdd4 as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call3(method, this as u32, platform::rel(0x80B7_59A0u32), 0x28);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC2150` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80064f50_80ac2150(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x80AC_1AE0usize), this as u32);
        let result_4 = call1(0x8006_5110, this as u32);
        if result_4 != 0 {
            call1(platform::rel(0x80AC_1ED0usize), this as u32);
        } else {
            let field_5fb = u32::from(read_u8(this + 0x5FB));
            if field_5fb != 0 {
                write_u8(this + 0x5FB, field_5fb.wrapping_sub(1) as u8);
            }
        }
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AC21F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80ac21f0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x14) as usize;
    call1(method, (this + 0x548) as u32);
    1
}

/// Calls `0x80AC1920`.
///
/// # Original (untabled)
/// - Address: `0x80AC22F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ac1920_80ac22f0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AC_1920usize), arg3);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AC2300` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80ac2300(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_5AE0u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC2320` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80ac2320(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_5A20u32));
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80AC2880` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80ac2880(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC2890` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_80064a30_80ac2890(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    if (field_0 as i8 as u32) < 4 {
        let field_504 = u32::from(read_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize));
        if field_504 == 0 {
            let field_ac = read_f32(object_4 + 0xAC);
            let field_d0 = read_f32(object_4 + 0xD0);
            let field_ac_2 = read_f32(this + 0xAC);
            let field_d0_2 = read_f32(this + 0xD0);
            let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
            let result_2 = method_call(result, fadds(f64::from(field_ac_2), f64::from(field_d0_2)), fadds(f64::from(field_ac), f64::from(field_d0)), field_ac);
            write_u8(this + 0x348, result_2 as u8);
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method, (this + 0x394) as u32);
            let vtable = read_u32(result_3 as usize) as usize;
            let method_3 = read_u32(vtable + 0x14) as usize;
            let result_4 = call2(method_3, result_3, platform::rel(0x80B7_59A0u32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_6 = read_u32(object_394_2 + 0x28) as usize;
                let result_5 = call1(method_6, (this + 0x394) as u32);
                let vtable_2 = read_u32(result_5 as usize) as usize;
                let method_4 = read_u32(vtable_2 + 0x14) as usize;
                let result_6 = call2(method_4, result_5, platform::rel(0x80B7_59E0u32));
                if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                    let object_394_3 = read_u32(this + 0x394) as usize;
                    let method_7 = read_u32(object_394_3 + 0x28) as usize;
                    let result_7 = call1(method_7, (this + 0x394) as u32);
                    let vtable_3 = read_u32(result_7 as usize) as usize;
                    let method_8 = read_u32(vtable_3 + 0x14) as usize;
                    let result_8 = call2(method_8, result_7, platform::rel(0x80B7_5B20u32));
                    if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                        write_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
                        call1(platform::rel(0x80AC_1920usize), this as u32);
                        call1(platform::rel(0x80AC_1B90usize), this as u32);
                        let object_60_2 = read_u32(this + 0x60) as usize;
                        let method_9 = read_u32(object_60_2 + 0xD4) as usize;
                        call2(method_9, this as u32, platform::rel(0x80B7_5AE0u32));
                        write_u8(this + 0x38D, (field_0 as i8 as u32) as u8);
                        return 1;
                    }
                }
            }
            let result_12 = call1(0x8009_F690, object_4 as u32);
            let result_13 = call2(0x8009_F710, (this + 0x510) as u32, result_12);
            let global = read_f32(0x8042_CC88);
            let global_2 = read_u32(0x8042_A050);
            let global_3 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
            method_call(global_2, this as u32, result_13, field_0 as i8 as u32, global, global_3);
            write_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
            call1(platform::rel(0x80AC_1920usize), this as u32);
            call1(platform::rel(0x80AC_1B90usize), this as u32);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_3 + 0xD4) as usize;
            call2(method_5, this as u32, platform::rel(0x80B7_5AE0u32));
            write_u8(this + 0x38D, (field_0 as i8 as u32) as u8);
        }
    }
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AC2C10` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80ac2c10(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC2E60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac2e60() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AC2FF0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80ac2ff0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_027Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC3010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac3010() {
}

/// Stores 2 fields, starting at `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80AC3160` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_120_80ac3160(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_120 = read_u32(this + 0x120);
    let field_7f4cfdd4 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_022Cu32))) as usize) as i16 as u32;
    write_u32(this + 0x120, field_120 | 4);
    write_u16(this + 0x102, field_7f4cfdd4 as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC3190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac3190() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC3230` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_8005f900_80ac3230(this: usize) -> u32 {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 4);
    let field_38d = u32::from(read_u8(this + 0x38D));
    let result = call1(0x8005_F900, field_38d as i8 as u32);
    let field_1035 = u32::from(read_u8(result.wrapping_add(0x1035) as usize));
    if field_1035 == 1 {
        write_u8(this + 0x391, 0);
    } else {
        write_u8(this + 0x391, 1);
    }
    let object_391 = u32::from(read_u8(this + 0x391));
    let field_178 = read_u32(this + 0x178);
    let field_7fbd44e8 = u32::from(read_u8(object_391.wrapping_sub(0x7FBD_44E8) as usize));
    write_u8(this + 0x1E7, field_7fbd44e8 as u8);
    write_u8(this + 0x2D1, field_7fbd44e8 as u8);
    write_u32(this + 0x178, field_178 | 0x90);
    write_u8(this + 0x175, 9);
    let result_2 = call4(0x800D_98F0, (this + 0x2DC) as u32, 0, field_178 | 0x90, field_7fbd44e8);
    let field_120_2 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120_2 & 0xFFFF_FFFD);
    result_2
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC33C0` (`d_enemiesNP`), 468 bytes.
pub unsafe fn step_through_8005f900_80ac33c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_38d = u32::from(read_u8(this + 0x38D));
    let result = call1(0x8005_F900, field_38d as i8 as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_5 = read_u32(object_5c0 + 0x14) as usize;
    call1(method_5, (this + 0x5C0) as u32);
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_4 = call1(platform::rel(0x80AC_1E10usize), this as u32);
    let chosen: u32;
    if result_4 == 0 {
        let field_348 = u32::from(read_u8(result.wrapping_add(0x348) as usize));
        write_u8(this + 0x348, field_348 as u8);
        let result_5 = call1(0x8009_63B0, this as u32);
        if result_5 != 0 {
            let result_6 = call2(platform::rel(0x80AC_1BF0usize), this as u32, result);
            return result_6;
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60 + 0xD4) as usize;
        let result_7 = call2(method_4, this as u32, platform::rel(0x80B7_5B20u32));
        chosen = result_7;
    } else {
        let field_12c = read_u32(this + 0x12C);
        let chosen_2: u32;
        if field_12c & 1 != 0 {
            let field_130 = u32::from(read_u8(this + 0x130));
            write_u8(this + 0x348, field_130 as u8);
            let field_7f4cfdd4 = read_u16(((field_130 << 1).wrapping_add(platform::rel(0x80B3_022Cu32))) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7f4cfdd4 as u16);
            let result_8 = call2(0x8009_63B0, this as u32, platform::rel(0x80B3_022Cu32));
            if result_8 != 0 {
                let result_9 = call2(platform::rel(0x80AC_1BF0usize), this as u32, result);
                return result_9;
            }
            let object_348 = u32::from(read_u8(this + 0x348));
            let field_274 = read_u32(this + 0x274);
            if field_274 & (0x15u32.checked_shl(object_348 & 63).unwrap_or(0)) == 0 {
                write_u32(stack, 0x4330_0000);
                let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
                let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_0328usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_0328usize) + 4)));
                let global_2 = read_f32(platform::rel(0x80B3_02F4usize));
                write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
                let field_ac = read_f32(this + 0xAC);
                let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
            }
            let field_12c_2 = read_u32(this + 0x12C);
            if field_12c_2 & 2 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_2 + 0xD4) as usize;
                let result_10 = call2(method_3, this as u32, platform::rel(0x80B7_5AA0u32));
                return result_10;
            }
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_3 + 0xD4) as usize;
            let result_11 = call2(method_2, this as u32, platform::rel(0x80B7_5A20u32));
            chosen_2 = result_11;
        } else {
            let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
            write_u16(this + 0x102, field_102 as u16);
            let global_3 = read_f32(platform::rel(0x80B3_02DCusize));
            let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
            let result_12 = method_call(this as u32, (this + 0xAC) as u32, global_3);
            chosen_2 = result_12;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 9 fields, starting at `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80AC35A0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn copy_into_120_80ac35a0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_38d = u32::from(read_u8(this + 0x38D));
    let field_120 = read_u32(this + 0x120);
    let field_7f4cfcd0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0330u32))) as usize);
    let field_7f4cfdd4 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_022Cu32))) as usize) as i16 as u32;
    let global = read_f32(platform::rel(0x80B3_0338usize));
    let global_2 = read_f32(platform::rel(0x80B3_027Cusize));
    write_u32(this + 0x120, field_120 | 4);
    write_u32(this + 0x134, 0);
    write_f32(this + 0x11C, global);
    write_f32(this + 0xE8, field_7f4cfcd0);
    write_f32(this + 0xF4, global_2);
    write_u16(this + 0x102, field_7f4cfdd4 as u16);
    write_u16((((this as u32).wrapping_add((field_38d as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0xA);
    let field_178 = read_u32(this + 0x178);
    write_u8(this + 0x175, 9);
    write_u32(this + 0x178, field_178 | 0x90);
    field_7f4cfcd0
}

/// Stores 5 fields, starting at `+0x134`.
///
/// # Original (untabled)
/// - Address: `0x80AC3620` (`d_enemiesNP`), 48 bytes.
pub unsafe fn copy_into_134_80ac3620(this: usize) {
    let field_178 = read_u32(this + 0x178);
    let global = read_f32(platform::rel(0x80B3_027Cusize));
    write_u32(this + 0x134, 0);
    write_f32(this + 0x11C, global);
    write_f32(this + 0xF4, global);
    write_u8(this + 0x175, 0);
    write_u32(this + 0x178, field_178 & 0xFFFF_FF6F);
}

/// Stores 3 fields, starting at `+0x134`.
///
/// # Original (untabled)
/// - Address: `0x80AC3850` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_134_80ac3850(this: usize) {
    let field_178 = read_u32(this + 0x178);
    write_u32(this + 0x134, 0);
    write_u8(this + 0x175, 0);
    write_u32(this + 0x178, field_178 & 0xFFFF_FF6F);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC3A50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac3a50() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC3B30` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80ac1800_80ac3b30(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0228usize));
    let global_2 = read_f32(platform::rel(0x80B3_0224usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_1800usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(arg3, 0, 0, global, global_2);
    let result_2 = call1(0x800A_16A0, arg3);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AC3B80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80ac3b80(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC3B90` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_800a1830_80ac3b90(this: usize) -> u32 {
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method = read_u32(object_5c0 + 0x14) as usize;
    call1(method, (this + 0x5C0) as u32);
    let object_548 = read_u32(this + 0x548) as usize;
    let method_2 = read_u32(object_548 + 0x1C) as usize;
    call1(method_2, (this + 0x548) as u32);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let result_3 = call1(0x800A_1830, this as u32);
    write_u16(this + 0x102, field_102 as u16);
    result_3
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC3C00` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80166a70_80ac3c00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x588) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC3CA0` (`d_enemiesNP`), 1796 bytes.
pub unsafe fn step_through_80a00160_80ac3ca0() -> u32 {
    // The original's frame of 0x180 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 94]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0354usize));
    let global_2 = read_f32(platform::rel(0x80B3_0358usize));
    let global_3 = read_f32(platform::rel(0x80B3_035Cusize));
    let global_4 = read_f32(platform::rel(0x80B3_0360usize));
    let global_5 = read_f32(platform::rel(0x80B3_02DCusize));
    let global_6 = read_f32(platform::rel(0x80B3_0364usize));
    let global_7 = read_f32(platform::rel(0x80B3_027Cusize));
    let global_8 = read_f32(platform::rel(0x80B3_0350usize));
    write_f32(platform::rel(0x80B7_5978usize), global_7);
    write_f32(platform::rel(0x80B7_597Cusize), global_8);
    write_f32(platform::rel(0x80B7_5980usize), global_7);
    write_f32(stack + 0x144, global);
    write_f32(stack + 0x148, global_2);
    write_f32(stack + 0x14C, global_3);
    write_f32(platform::rel(0x80B5_8C60usize), global);
    write_f32(platform::rel(0x80B5_8C64usize), global_2);
    write_f32(platform::rel(0x80B5_8C68usize), global_3);
    write_f32(stack + 0x138, global_4);
    write_f32(stack + 0x13C, global_5);
    write_f32(stack + 0x140, global_6);
    write_f32(platform::rel(0x80B5_8C78usize), global_4);
    write_f32(platform::rel(0x80B5_8C7Cusize), global_5);
    write_f32(platform::rel(0x80B5_8C80usize), global_6);
    write_f32(stack + 0x12C, global_4);
    write_f32(stack + 0x130, global_5);
    write_f32(stack + 0x134, global_6);
    write_f32(platform::rel(0x80B5_8C90usize), global_4);
    write_f32(platform::rel(0x80B5_8C94usize), global_5);
    write_f32(platform::rel(0x80B5_8C98usize), global_6);
    write_f32(stack + 0x120, global);
    write_f32(stack + 0x124, global_2);
    write_f32(stack + 0x128, global_3);
    write_f32(platform::rel(0x80B5_8CA8usize), global);
    write_f32(platform::rel(0x80B5_8CACusize), global_2);
    write_f32(platform::rel(0x80B5_8CB0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80AC_43B0u32), platform::rel(0x80B7_5984u32), platform::rel(0x80B5_8C60u32), platform::rel(0x80B7_5978u32), platform::rel(0x80B3_0200u32), global_5, global_4, global_3, global_2, global, global_8, global_7);
    let global_9 = read_u32(platform::rel(0x80B5_8FD0usize));
    let global_10 = read_u32(platform::rel(0x80B5_8FD4usize));
    let global_11 = read_u32(platform::rel(0x80B5_8FD8usize));
    let global_12 = read_u32(platform::rel(0x80B5_8FDCusize));
    let global_13 = read_u32(platform::rel(0x80B5_8FE0usize));
    let global_14 = read_u32(platform::rel(0x80B5_8FE4usize));
    let global_15 = read_u32(platform::rel(0x80B5_8FE8usize));
    let global_16 = read_u32(platform::rel(0x80B5_8FECusize));
    let global_17 = read_u32(platform::rel(0x80B5_8FF0usize));
    write_u32(stack + 0xFC, global_9);
    write_u32(stack + 0x100, global_10);
    write_u32(stack + 0x104, global_11);
    write_u32(stack + 0x108, global_12);
    write_u32(stack + 0x10C, global_13);
    write_u32(stack + 0x110, global_14);
    write_u32(stack + 0x114, global_15);
    write_u32(stack + 0x118, global_16);
    write_u32(stack + 0x11C, global_17);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_59A0u32), platform::rel(0x80B5_90F0u32), platform::rel(0x80B5_8FE8u32), global_16, global_15, global_14, global_13, global_12);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_59A0usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_59ACusize), local_11c);
    write_u32(platform::rel(0x80B7_59B0usize), local_120);
    write_u32(platform::rel(0x80B7_59B4usize), local_124);
    write_u32(platform::rel(0x80B7_59B8usize), local_110);
    write_u32(platform::rel(0x80B7_59BCusize), local_114);
    write_u32(platform::rel(0x80B7_59C0usize), local_118);
    write_u32(platform::rel(0x80B7_59C4usize), local_104);
    write_u32(platform::rel(0x80B7_59C8usize), local_108);
    write_u32(platform::rel(0x80B7_59CCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_59A0u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_5990u32), local_108, local_104, local_118, local_114, local_110);
    let global_18 = read_u32(platform::rel(0x80B5_8FF4usize));
    let global_19 = read_u32(platform::rel(0x80B5_8FF8usize));
    let global_20 = read_u32(platform::rel(0x80B5_8FFCusize));
    let global_21 = read_u32(platform::rel(0x80B5_9000usize));
    let global_22 = read_u32(platform::rel(0x80B5_9004usize));
    let global_23 = read_u32(platform::rel(0x80B5_9008usize));
    let global_24 = read_u32(platform::rel(0x80B5_900Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_9010usize));
    let global_26 = read_u32(platform::rel(0x80B5_9014usize));
    write_u32(stack + 0xD8, global_18);
    write_u32(stack + 0xDC, global_19);
    write_u32(stack + 0xE0, global_20);
    write_u32(stack + 0xE4, global_21);
    write_u32(stack + 0xE8, global_22);
    write_u32(stack + 0xEC, global_23);
    write_u32(stack + 0xF0, global_24);
    write_u32(stack + 0xF4, global_25);
    write_u32(stack + 0xF8, global_26);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_59E0u32), platform::rel(0x80B5_9110u32), platform::rel(0x80B5_900Cu32), global_25, global_24, global_23, global_22, global_21);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_59E0usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_59ECusize), local_f8);
    write_u32(platform::rel(0x80B7_59F0usize), local_fc);
    write_u32(platform::rel(0x80B7_59F4usize), local_100);
    write_u32(platform::rel(0x80B7_59F8usize), local_ec);
    write_u32(platform::rel(0x80B7_59FCusize), local_f0);
    write_u32(platform::rel(0x80B7_5A00usize), local_f4);
    write_u32(platform::rel(0x80B7_5A04usize), local_e0);
    write_u32(platform::rel(0x80B7_5A08usize), local_e4);
    write_u32(platform::rel(0x80B7_5A0Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_59E0u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_59D0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_27 = read_u32(platform::rel(0x80B5_9018usize));
    let global_28 = read_u32(platform::rel(0x80B5_901Cusize));
    let global_29 = read_u32(platform::rel(0x80B5_9020usize));
    let global_30 = read_u32(platform::rel(0x80B5_9024usize));
    let global_31 = read_u32(platform::rel(0x80B5_9028usize));
    let global_32 = read_u32(platform::rel(0x80B5_902Cusize));
    let global_33 = read_u32(platform::rel(0x80B5_9030usize));
    let global_34 = read_u32(platform::rel(0x80B5_9034usize));
    let global_35 = read_u32(platform::rel(0x80B5_9038usize));
    write_u32(stack + 0xB4, global_27);
    write_u32(stack + 0xB8, global_28);
    write_u32(stack + 0xBC, global_29);
    write_u32(stack + 0xC0, global_30);
    write_u32(stack + 0xC4, global_31);
    write_u32(stack + 0xC8, global_32);
    write_u32(stack + 0xCC, global_33);
    write_u32(stack + 0xD0, global_34);
    write_u32(stack + 0xD4, global_35);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5A20u32), platform::rel(0x80B5_9130u32), platform::rel(0x80B5_9030u32), global_34, global_33, global_32, global_31, global_30);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_5A20usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_5A2Cusize), local_d4);
    write_u32(platform::rel(0x80B7_5A30usize), local_d8);
    write_u32(platform::rel(0x80B7_5A34usize), local_dc);
    write_u32(platform::rel(0x80B7_5A38usize), local_c8);
    write_u32(platform::rel(0x80B7_5A3Cusize), local_cc);
    write_u32(platform::rel(0x80B7_5A40usize), local_d0);
    write_u32(platform::rel(0x80B7_5A44usize), local_bc);
    write_u32(platform::rel(0x80B7_5A48usize), local_c0);
    write_u32(platform::rel(0x80B7_5A4Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5A20u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_5A10u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_36 = read_u32(platform::rel(0x80B5_903Cusize));
    let global_37 = read_u32(platform::rel(0x80B5_9040usize));
    let global_38 = read_u32(platform::rel(0x80B5_9044usize));
    let global_39 = read_u32(platform::rel(0x80B5_9048usize));
    let global_40 = read_u32(platform::rel(0x80B5_904Cusize));
    let global_41 = read_u32(platform::rel(0x80B5_9050usize));
    let global_42 = read_u32(platform::rel(0x80B5_9054usize));
    let global_43 = read_u32(platform::rel(0x80B5_9058usize));
    let global_44 = read_u32(platform::rel(0x80B5_905Cusize));
    write_u32(stack + 0x90, global_36);
    write_u32(stack + 0x94, global_37);
    write_u32(stack + 0x98, global_38);
    write_u32(stack + 0x9C, global_39);
    write_u32(stack + 0xA0, global_40);
    write_u32(stack + 0xA4, global_41);
    write_u32(stack + 0xA8, global_42);
    write_u32(stack + 0xAC, global_43);
    write_u32(stack + 0xB0, global_44);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_44E0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B5_9054u32), global_43, global_42, global_41, global_40, global_39, global_38, global_37);
    call2(0x8015_F7C0, platform::rel(0x80B7_5A5Cu32), platform::rel(0x80B5_9150u32));
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_5A68usize), local_b0);
    write_u32(platform::rel(0x80B7_5A6Cusize), local_b4);
    write_u32(platform::rel(0x80B7_5A70usize), local_b8);
    write_u32(platform::rel(0x80B7_5A74usize), local_a4);
    write_u32(platform::rel(0x80B7_5A78usize), local_a8);
    write_u32(platform::rel(0x80B7_5A7Cusize), local_ac);
    write_u32(platform::rel(0x80B7_5A80usize), local_98);
    write_u32(platform::rel(0x80B7_5A84usize), local_9c);
    write_u32(platform::rel(0x80B7_5A88usize), local_a0);
    write_u32(platform::rel(0x80B7_5A5Cusize), platform::rel(0x80B5_91F8u32));
    write_u32(platform::rel(0x80B7_5A8Cusize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5A5Cu32), platform::rel(0x80AC_4470u32), platform::rel(0x80B7_5A50u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_45 = read_u32(platform::rel(0x80B5_9060usize));
    let global_46 = read_u32(platform::rel(0x80B5_9064usize));
    let global_47 = read_u32(platform::rel(0x80B5_9068usize));
    let global_48 = read_u32(platform::rel(0x80B5_906Cusize));
    let global_49 = read_u32(platform::rel(0x80B5_9070usize));
    let global_50 = read_u32(platform::rel(0x80B5_9074usize));
    let global_51 = read_u32(platform::rel(0x80B5_9078usize));
    let global_52 = read_u32(platform::rel(0x80B5_907Cusize));
    let global_53 = read_u32(platform::rel(0x80B5_9080usize));
    write_u32(stack + 0x6C, global_45);
    write_u32(stack + 0x70, global_46);
    write_u32(stack + 0x74, global_47);
    write_u32(stack + 0x78, global_48);
    write_u32(stack + 0x7C, global_49);
    write_u32(stack + 0x80, global_50);
    write_u32(stack + 0x84, global_51);
    write_u32(stack + 0x88, global_52);
    write_u32(stack + 0x8C, global_53);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5AA0u32), platform::rel(0x80B5_9170u32), platform::rel(0x80B5_9078u32), global_52, global_51, global_50, global_49, global_48);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_5AA0usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_5AACusize), local_8c);
    write_u32(platform::rel(0x80B7_5AB0usize), local_90);
    write_u32(platform::rel(0x80B7_5AB4usize), local_94);
    write_u32(platform::rel(0x80B7_5AB8usize), local_80);
    write_u32(platform::rel(0x80B7_5ABCusize), local_84);
    write_u32(platform::rel(0x80B7_5AC0usize), local_88);
    write_u32(platform::rel(0x80B7_5AC4usize), local_74);
    write_u32(platform::rel(0x80B7_5AC8usize), local_78);
    write_u32(platform::rel(0x80B7_5ACCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5AA0u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_5A90u32), local_78, local_74, local_88, local_84, local_80);
    let global_54 = read_u32(platform::rel(0x80B5_9084usize));
    let global_55 = read_u32(platform::rel(0x80B5_9088usize));
    let global_56 = read_u32(platform::rel(0x80B5_908Cusize));
    let global_57 = read_u32(platform::rel(0x80B5_9090usize));
    let global_58 = read_u32(platform::rel(0x80B5_9094usize));
    let global_59 = read_u32(platform::rel(0x80B5_9098usize));
    let global_60 = read_u32(platform::rel(0x80B5_909Cusize));
    let global_61 = read_u32(platform::rel(0x80B5_90A0usize));
    let global_62 = read_u32(platform::rel(0x80B5_90A4usize));
    write_u32(stack + 0x48, global_54);
    write_u32(stack + 0x4C, global_55);
    write_u32(stack + 0x50, global_56);
    write_u32(stack + 0x54, global_57);
    write_u32(stack + 0x58, global_58);
    write_u32(stack + 0x5C, global_59);
    write_u32(stack + 0x60, global_60);
    write_u32(stack + 0x64, global_61);
    write_u32(stack + 0x68, global_62);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5AE0u32), platform::rel(0x80B5_9190u32), platform::rel(0x80B5_909Cu32), global_61, global_60, global_59, global_58, global_57);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_5AE0usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_5AECusize), local_68);
    write_u32(platform::rel(0x80B7_5AF0usize), local_6c);
    write_u32(platform::rel(0x80B7_5AF4usize), local_70);
    write_u32(platform::rel(0x80B7_5AF8usize), local_5c);
    write_u32(platform::rel(0x80B7_5AFCusize), local_60);
    write_u32(platform::rel(0x80B7_5B00usize), local_64);
    write_u32(platform::rel(0x80B7_5B04usize), local_50);
    write_u32(platform::rel(0x80B7_5B08usize), local_54);
    write_u32(platform::rel(0x80B7_5B0Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5AE0u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_5AD0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_63 = read_u32(platform::rel(0x80B5_90A8usize));
    let global_64 = read_u32(platform::rel(0x80B5_90ACusize));
    let global_65 = read_u32(platform::rel(0x80B5_90B0usize));
    let global_66 = read_u32(platform::rel(0x80B5_90B4usize));
    let global_67 = read_u32(platform::rel(0x80B5_90B8usize));
    let global_68 = read_u32(platform::rel(0x80B5_90BCusize));
    let global_69 = read_u32(platform::rel(0x80B5_90C0usize));
    let global_70 = read_u32(platform::rel(0x80B5_90C4usize));
    let global_71 = read_u32(platform::rel(0x80B5_90C8usize));
    write_u32(stack + 0x24, global_63);
    write_u32(stack + 0x28, global_64);
    write_u32(stack + 0x2C, global_65);
    write_u32(stack + 0x30, global_66);
    write_u32(stack + 0x34, global_67);
    write_u32(stack + 0x38, global_68);
    write_u32(stack + 0x3C, global_69);
    write_u32(stack + 0x40, global_70);
    write_u32(stack + 0x44, global_71);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5B20u32), platform::rel(0x80B5_91B0u32), platform::rel(0x80B5_90C0u32), global_70, global_69, global_68, global_67, global_66);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_5B20usize), platform::rel(0x80B5_922Cu32));
    write_u32(platform::rel(0x80B7_5B2Cusize), local_44);
    write_u32(platform::rel(0x80B7_5B30usize), local_48);
    write_u32(platform::rel(0x80B7_5B34usize), local_4c);
    write_u32(platform::rel(0x80B7_5B38usize), local_38);
    write_u32(platform::rel(0x80B7_5B3Cusize), local_3c);
    write_u32(platform::rel(0x80B7_5B40usize), local_40);
    write_u32(platform::rel(0x80B7_5B44usize), local_2c);
    write_u32(platform::rel(0x80B7_5B48usize), local_30);
    write_u32(platform::rel(0x80B7_5B4Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5B20u32), platform::rel(0x80AC_4410u32), platform::rel(0x80B7_5B10u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_72 = read_u32(platform::rel(0x80B5_90CCusize));
    let global_73 = read_u32(platform::rel(0x80B5_90D0usize));
    let global_74 = read_u32(platform::rel(0x80B5_90D4usize));
    let global_75 = read_u32(platform::rel(0x80B5_90D8usize));
    let global_76 = read_u32(platform::rel(0x80B5_90DCusize));
    let global_77 = read_u32(platform::rel(0x80B5_90E0usize));
    let global_78 = read_u32(platform::rel(0x80B5_90E4usize));
    let global_79 = read_u32(platform::rel(0x80B5_90E8usize));
    let global_80 = read_u32(platform::rel(0x80B5_90ECusize));
    write_u32(stack, global_72);
    write_u32(stack + 4, global_73);
    write_u32(stack + 8, global_74);
    write_u32(stack + 0xC, global_75);
    write_u32(stack + 0x10, global_76);
    write_u32(stack + 0x14, global_77);
    write_u32(stack + 0x18, global_78);
    write_u32(stack + 0x1C, global_79);
    write_u32(stack + 0x20, global_80);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_44D0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_17 = method_call(platform::rel(0x80B5_90E4u32), global_79, global_78, global_77, global_76, global_75, global_74, global_73);
    call2(0x8015_F7C0, platform::rel(0x80B7_5B5Cu32), platform::rel(0x80B5_91D4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5B68usize), local_20);
    write_u32(platform::rel(0x80B7_5B6Cusize), local_24);
    write_u32(platform::rel(0x80B7_5B70usize), local_28);
    write_u32(platform::rel(0x80B7_5B74usize), local_14);
    write_u32(platform::rel(0x80B7_5B78usize), local_18);
    write_u32(platform::rel(0x80B7_5B7Cusize), local_1c);
    write_u32(platform::rel(0x80B7_5B80usize), local_8);
    write_u32(platform::rel(0x80B7_5B84usize), local_c);
    write_u32(platform::rel(0x80B7_5B88usize), local_10);
    write_u32(platform::rel(0x80B7_5B5Cusize), platform::rel(0x80B5_91F8u32));
    write_u32(platform::rel(0x80B7_5B8Cusize), result_17);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_19 = method_call(platform::rel(0x80B7_5B5Cu32), platform::rel(0x80AC_4470u32), platform::rel(0x80B7_5B50u32), local_c, local_8, local_1c, local_18, local_14);
    result_19
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80AC43B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80ac43b0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80B5_8C60u32), platform::rel(0x80AC_43D0u32), 0x18, 4);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AC43D0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80ac43d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC44F0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80ac45d0_80ac44f0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AC_45D0usize), field_30);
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
/// - Address: `0x80AC4740` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ac4740(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC4D90` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80039e50_80ac4d90(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8003_9E50, this as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC4DE0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_virtual_80ac4de0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_5BB0u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, platform::rel(0x80B7_5C30u32));
        chosen = result_3;
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_4 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_5 = call2(method_6, result_4, platform::rel(0x80B7_5BF0u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0xD4) as usize;
            let result_6 = call2(method_5, this as u32, platform::rel(0x80B7_5C70u32));
            chosen_2 = result_6;
        } else {
            chosen_2 = result_5;
        }
        chosen = chosen_2;
    }
    chosen
}
