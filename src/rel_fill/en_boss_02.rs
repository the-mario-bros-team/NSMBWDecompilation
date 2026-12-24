//! `d_en_bossNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C391A0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c391a0(this: usize) -> u32 {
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
        let global = read_u16(platform::rel(0x80C6_62DAusize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let global_2 = read_u16(platform::rel(0x80C6_62DCusize)) as i16 as u32;
        chosen_3 = global_2;
    }
    chosen_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39240` (`d_en_bossNP`), 192 bytes.
pub unsafe fn step_through_virtual_80c39240(this: usize) -> u32 {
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
        let global = read_u16(platform::rel(0x80C6_62D4usize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let object_5f8_3 = read_u32(this + 0x5F8) as usize;
        let vtable_3 = read_u32(object_5f8_3) as usize;
        let method_3 = read_u32(vtable_3 + 0x10) as usize;
        let result_3 = call1(method_3, object_5f8_3 as u32);
        let chosen_4: u32;
        if result_3 != 0 {
            let global_2 = read_u16(platform::rel(0x80C6_62D6usize)) as i16 as u32;
            chosen_4 = global_2;
        } else {
            let global_3 = read_u16(platform::rel(0x80C6_62D8usize)) as i16 as u32;
            chosen_4 = global_3;
        }
        chosen_3 = chosen_4;
    }
    chosen_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C39300` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c39300() -> f32 {
    let global = read_f32(platform::rel(0x80C6_62F4usize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C39310` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c39310(this: usize) {
    let global = read_f32(platform::rel(0x80C6_62F8usize));
    write_f32(this + 0xACC, global);
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C39330` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c39330(this: usize) {
    let global = read_f32(platform::rel(0x80C6_62E4usize));
    write_f32(this, global);
    let global_2 = read_f32(platform::rel(0x80C6_62E8usize));
    write_f32(this + 4, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_62ECusize));
    write_f32(this + 8, global_3);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C39360` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c39360() -> u32 {
    let global = read_u16(platform::rel(0x80C6_62F0usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C39370` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c39370() -> u32 {
    let global = read_u16(platform::rel(0x80C6_62FCusize)) as i16 as u32;
    global
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39550` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_8023a0b0_80c39550(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_63C8u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_859Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    write_u8(this + 0x432, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_85FCusize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_6 = method_call(this as u32, (this + 0xAC) as u32, global_3);
    write_u8(this + 0x348, result_6 as u8);
    let field_7fbd3e5c = read_u16(((result_6.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0xEB8, 0);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_u32(this + 0x794, 1);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x598) as usize;
    let result_7 = call3(method_2, this as u32, field_7fbd3e5c, result_6.rotate_left(1) & 0x1FE);
    result_7
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C39650` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c39650() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39660` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80c39660(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_8600usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_FE34u32), global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C39800` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c39800() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39810` (`d_en_bossNP`), 416 bytes.
pub unsafe fn step_through_801690e0_80c39810(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    call3(method, (this + 0x544) as u32, 0x53B, 0);
    let global = read_f32(platform::rel(0x80C5_85CCusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x644) as u32, global);
    if result_2 != 0 {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544_2 + 0x24) as usize;
        call3(method_2, (this + 0x544) as u32, 0x53E, 0);
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8608usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, global_2);
        if result_4 != 0 {
            let object_544_3 = read_u32(this + 0x544) as usize;
            let method_3 = read_u32(object_544_3 + 0x24) as usize;
            call3(method_3, (this + 0x544) as u32, 0x53F, 0);
        }
    }
    let global_3 = read_f32(platform::rel(0x80C6_62C8usize));
    let method_call = platform::guest_fn!(platform::rel(0x80C3_9410usize), fn(u32, u32) -> f32);
    let result_6 = method_call(this as u32, platform::rel(0x80C6_62B0u32));
    let method_call = platform::guest_fn!(platform::rel(0x80C3_9380usize), fn(u32, f32) -> u32);
    method_call(this as u32, (f64::from(global_3) * f64::from(result_6)) as f32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method_4 = read_u32(object_604 + 0x1C) as usize;
    call1(method_4, (this + 0x604) as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_11 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_11 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global_4 = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global_4 {
            write_f32(this + 0xEC, global_4);
        }
    }
    let result_12 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_12 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_859Cusize));
        write_f32(this + 0xE8, global_5);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60 + 0x4C4) as usize;
    let result_13 = call1(method_5, this as u32);
    let result_14 = call2(0x800A_A620, this as u32, result_13 as i16 as u32);
    let chosen: u32;
    if result_14 != 0 {
        let field_500 = u32::from(read_u16(this + 0x500));
        let chosen_2: u32;
        if field_500 == 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_2 + 0xD4) as usize;
            let result_15 = call2(method_6, this as u32, platform::rel(0x80C6_FA34u32));
            chosen_2 = result_15;
        } else {
            chosen_2 = result_14;
        }
        chosen = chosen_2;
    } else {
        chosen = result_14;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C39AA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c39aa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C39CD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c39cd0() {
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39CE0` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_801690e0_80c39ce0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    call3(method, (this + 0x544) as u32, 0x53B, 0);
    let global = read_f32(platform::rel(0x80C5_85CCusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x644) as u32, global);
    if result_2 != 0 {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544_2 + 0x24) as usize;
        call3(method_2, (this + 0x544) as u32, 0x53E, 0);
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8608usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, global_2);
        if result_4 != 0 {
            let object_544_3 = read_u32(this + 0x544) as usize;
            let method_3 = read_u32(object_544_3 + 0x24) as usize;
            call3(method_3, (this + 0x544) as u32, 0x53F, 0);
        }
    }
    let object_604 = read_u32(this + 0x604) as usize;
    let method_4 = read_u32(object_604 + 0x1C) as usize;
    call1(method_4, (this + 0x604) as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_9 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_9 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global_3 {
            write_f32(this + 0xEC, global_3);
        }
    }
    let result_10 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_10 != 0 {
        let global_4 = read_f32(platform::rel(0x80C5_859Cusize));
        write_f32(this + 0xE8, global_4);
    }
    let global_5 = read_f32(platform::rel(0x80C6_62CCusize));
    let method_call = platform::guest_fn!(platform::rel(0x80C3_9410usize), fn(u32, u32) -> f32);
    let result_11 = method_call(this as u32, platform::rel(0x80C6_62B0u32));
    let method_call = platform::guest_fn!(platform::rel(0x80C3_9380usize), fn(u32, f32) -> u32);
    method_call(this as u32, (f64::from(global_5) * f64::from(result_11)) as f32);
    call1(platform::rel(0x80C3_8900usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60 + 0x4C4) as usize;
    let result_14 = call1(method_5, this as u32);
    let result_15 = call2(0x800A_A620, this as u32, result_14 as i16 as u32);
    let field_e8 = read_f32(this + 0xE8);
    let field_11c = read_f32(this + 0x11C);
    let chosen: u32;
    if field_e8.abs() < field_11c {
        let chosen_2: u32;
        if result_15 != 0 {
            let global_6 = read_f32(platform::rel(0x80C5_859Cusize));
            write_f32(this + 0xE8, global_6);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_2 + 0x4B0) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, field_e8.abs());
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_7 = read_u32(object_60_3 + 0xD4) as usize;
            let result_17 = call2(method_7, this as u32, platform::rel(0x80C6_FAB4u32));
            chosen_2 = result_17;
        } else {
            chosen_2 = result_15;
        }
        chosen = chosen_2;
    } else {
        chosen = result_15;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C39F80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c39f80() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39F90` (`d_en_bossNP`), 316 bytes.
pub unsafe fn step_through_8006cd90_80c39f90(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_859Cusize));
        write_f32(this + 0xE8, global_2);
    }
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let result_6 = call3(0x8015_F4F0, (this + 0xEB8) as u32, 0, 0xC00);
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0x480) as usize;
            let result_7 = call1(method_2, this as u32);
            if result_7 != 0 {
                if result_6 != 0 {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60_2 + 0x4B0) as usize;
                    call1(method_3, this as u32);
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_4 = read_u32(object_60_3 + 0xD4) as usize;
                    call2(method_4, this as u32, platform::rel(0x80C6_FAF4u32));
                }
            }
            return;
        }
    } else {
        call1(platform::rel(0x80C3_8900usize), this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            write_u32(this + 0x360, 2);
            return;
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A0D0` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800ac310_80c3a0d0(this: usize) -> u32 {
    call1(0x800A_C310, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CC88u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3A130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3a130() {
}

/// Calls `0x800AC3A0`.
///
/// # Original (untabled)
/// - Address: `0x80C3A140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac3a0_80c3a140(arg3: u32) -> u32 {
    let result = call1(0x800A_C3A0, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A150` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_800ac470_80c3a150(this: usize) -> u32 {
    call1(0x800A_C470, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, result_2, platform::rel(0x8082_CCC8u32));
        let result_4 = call1(platform::rel(0x80C3_8FD0usize), this as u32);
        chosen = result_4;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3A1C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3a1c0() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A1D0` (`d_en_bossNP`), 408 bytes.
pub unsafe fn step_through_80166280_80c3a1d0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_758 = read_u32(this + 0x758) as usize;
    let field_10 = read_u32(object_758 + 0x10);
    if field_10 != 0 {
        call2(0x8016_6280, (this + 0x67C) as u32, 1);
    }
    call1(platform::rel(0x80C3_9000usize), this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
    }
    let result_6 = call1(0x800A_A2A0, this as u32);
    write_u32(this + 0x764, result_6);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x480) as usize;
    let result_7 = call1(method_2, this as u32);
    call1(0x800A_A400, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x578) as usize;
    let result_9 = call1(method_3, this as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let field_770 = read_u32(this + 0x770);
            let chosen_2: u32;
            if field_770 == 0 {
                chosen_2 = 0;
            } else {
                let result_10 = call1(0x8016_2D00, field_770);
                chosen_2 = result_10;
            }
            call2(0x800A_A6A0, this as u32, chosen_2);
            let field_768 = read_u32(this + 0x768);
            write_u32(this + 0x768, field_768.wrapping_sub(1));
            let chosen_3: u32;
            if (field_768.wrapping_sub(1) as i32) <= 0 {
                let chosen_4: u32;
                if result_7 != 0 {
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_4 = read_u32(object_60_3 + 0xD4) as usize;
                    let result_12 = call2(method_4, this as u32, 0x8035_8344);
                    chosen_4 = result_12;
                } else {
                    chosen_4 = field_768;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = field_768;
            }
            return chosen_3;
        }
        chosen = result_9;
    } else {
        let result_13 = call1(0x800A_B650, this as u32);
        if result_13 != 0 {
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_4 + 0x4CC) as usize;
            let result_14 = call1(method_5, this as u32);
            write_u32(this + 0x770, result_14);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0x4A4) as usize;
            let result_15 = call1(method_6, this as u32);
            write_u32(this + 0x768, result_15 as i16 as u32);
            write_u32(this + 0x360, 2);
            return result_15 as i16 as u32;
        }
        chosen = result_13;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A370` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800ac7a0_80c3a370(this: usize) -> u32 {
    call1(0x800A_C7A0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CD08u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3A3D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3a3d0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A3E0` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_800ac850_80c3a3e0(arg3: u32) -> u32 {
    call1(0x800A_C850, arg3);
    let result_2 = call1(platform::rel(0x80C3_9000usize), arg3);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A420` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800aca40_80c3a420(this: usize) -> u32 {
    call1(0x800A_CA40, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CD48u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3A480` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3a480() {
}

/// Calls `0x800ACB00`.
///
/// # Original (untabled)
/// - Address: `0x80C3A490` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acb00_80c3a490(arg3: u32) -> u32 {
    let result = call1(0x800A_CB00, arg3);
    result
}

/// Calls `0x800ADAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C3A6B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800adaf0_80c3a6b0(arg3: u32) -> u32 {
    let result = call1(0x800A_DAF0, arg3);
    result
}

/// Stores to `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C3A940` (`d_en_bossNP`), 28 bytes.
pub unsafe fn set_f4_80c3a940(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e94 = read_f32((((this as u32).wrapping_add((field_348 ^ 1) << 2)).wrapping_add(0xE94)) as usize);
    write_f32(this + 0xF4, field_e94);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3A960` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3a960() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3A970` (`d_en_bossNP`), 300 bytes.
pub unsafe fn step_through_8006cd90_80c3a970(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x548) as usize;
    call1(method, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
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
    let global_2 = read_f32(platform::rel(0x80C5_859Cusize));
    let global_3 = read_f32(platform::rel(0x80C6_6314usize));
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
        let result_7 = method_call(this as u32, platform::rel(0x80C6_62B0u32), chosen, global_3);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_7)) as u16);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        call3(method_3, this as u32, platform::rel(0x80C6_FC74u32), 0x8042_C1A0);
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3AAA0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800adce0_80c3aaa0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x654) as usize;
    let result = call2(method, this as u32, 1);
    write_u32(this + 0xE74, result);
    let result_2 = call1(0x800A_DCE0, this as u32);
    result_2
}

/// Calls `0x800ADE40`.
///
/// # Original (untabled)
/// - Address: `0x80C3AAF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ade40_80c3aaf0(arg3: u32) -> u32 {
    let result = call1(0x800A_DE40, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3AF70` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800ae580_80c3af70(this: usize) -> u32 {
    call1(0x800A_E580, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CE44u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800AE660`.
///
/// # Original (untabled)
/// - Address: `0x80C3AFD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae660_80c3afd0(arg3: u32) -> u32 {
    let result = call1(0x800A_E660, arg3);
    result
}

/// Calls `0x800AE670`.
///
/// # Original (untabled)
/// - Address: `0x80C3AFE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae670_80c3afe0(arg3: u32) -> u32 {
    let result = call1(0x800A_E670, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3AFF0` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800ae750_80c3aff0(this: usize) -> u32 {
    call1(0x800A_E750, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CE84u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800AE820`.
///
/// # Original (untabled)
/// - Address: `0x80C3B050` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae820_80c3b050(arg3: u32) -> u32 {
    let result = call1(0x800A_E820, arg3);
    result
}

/// Calls `0x800AE830`.
///
/// # Original (untabled)
/// - Address: `0x80C3B060` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae830_80c3b060(arg3: u32) -> u32 {
    let result = call1(0x800A_E830, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B070` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800ae8b0_80c3b070(this: usize) -> u32 {
    call1(0x800A_E8B0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CEC4u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800AE990`.
///
/// # Original (untabled)
/// - Address: `0x80C3B0D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae990_80c3b0d0(arg3: u32) -> u32 {
    let result = call1(0x800A_E990, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B0E0` (`d_en_bossNP`), 120 bytes.
pub unsafe fn step_through_800ae9a0_80c3b0e0(this: usize) -> u32 {
    call1(0x800A_E9A0, this as u32);
    let global = read_f32(platform::rel(0x80C5_861Cusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x644) as u32, global);
    if result_2 == 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8620usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_3 = method_call((this + 0x644) as u32, global_2);
        if result_3 == 0 {
            return result_3;
        }
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_4 = call3(method, (this + 0x544) as u32, 0x544, 0);
    result_4
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B160` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_800aeaa0_80c3b160(this: usize) -> u32 {
    call1(0x800A_EAA0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_2 = call1(method, this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8082_CF04u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800AEB70`.
///
/// # Original (untabled)
/// - Address: `0x80C3B1C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800aeb70_80c3b1c0(arg3: u32) -> u32 {
    let result = call1(0x800A_EB70, arg3);
    result
}

/// Calls `0x800AEB80`.
///
/// # Original (untabled)
/// - Address: `0x80C3B1D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800aeb80_80c3b1d0(arg3: u32) -> u32 {
    let result = call1(0x800A_EB80, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B1E0` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c3b1e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_85E0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_85E0usize) + 4)));
    let global_2 = read_u16(platform::rel(0x80C6_6320usize)) as i16 as u32;
    write_u32(stack + 8, 0x4330_0000);
    let object_760 = read_u32(this + 0x760) as usize;
    write_u32(stack + 0xC, global_2 ^ 0x8000_0000);
    let field_14 = read_u32(object_760 + 0x14);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let method_call = platform::guest_fn!(0x8023_A0B0, fn(u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x600) as u32, field_14, global_2 ^ 0x8000_0000, global as f32);
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, fsubs(local_10, global));
    let global_3 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_3);
    let object_760_2 = read_u32(this + 0x760) as usize;
    let field_14_2 = read_u32(object_760_2 + 0x14);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, field_14_2);
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_4 = read_f32(platform::rel(0x80C5_859Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    let result_8 = method_call((this + 0x6AC) as u32, 0, global_5);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3B2F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3b2f0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B300` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_8006cde0_80c3b300(this: usize) {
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
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
            let object_60 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80C6_FE74u32), field_ec);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B3B0` (`d_en_bossNP`), 316 bytes.
pub unsafe fn step_through_8023a0b0_80c3b3b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_18 = read_u32(object_760 + 0x18);
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_18);
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_859Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let object_760_2 = read_u32(this + 0x760) as usize;
    let field_18_2 = read_u32(object_760_2 + 0x18);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, field_18_2);
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_859Cusize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C5_85A0usize));
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x545, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let global_7 = read_f32(platform::rel(0x80C5_8624usize));
    write_f32(this + 0xB4, global_7);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3B4F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3b4f0() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B500` (`d_en_bossNP`), 424 bytes.
pub unsafe fn step_through_8006cde0_80c3b500(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8628usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x644) as u32, global);
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_85A0usize));
        let method_4 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544 + 0x24) as usize;
        call3(method_5, (this + 0x544) as u32, 0x546, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_862Cusize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_3);
        if result_9 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_85A0usize));
            let method_6 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_7 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_7, (this + 0x544) as u32, 0x547, 0);
        }
    }
    let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_12 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global_5 = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global_5 {
            write_f32(this + 0xEC, global_5);
        }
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B6B0` (`d_en_bossNP`), 172 bytes.
pub unsafe fn step_through_8023a0b0_80c3b6b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_1c = read_u32(object_760 + 0x1C);
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_1c);
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_859Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_85A0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let field_120 = read_u32(this + 0x120);
    let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    write_u32(this + 0x360, 1);
    field_384 | 3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3B760` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3b760() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B770` (`d_en_bossNP`), 296 bytes.
pub unsafe fn step_through_8006cde0_80c3b770(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x584) as usize;
    call1(method_2, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
    }
    let result_6 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let result_7 = call2(method_3, this as u32, platform::rel(0x80C6_FEF4u32));
        chosen = result_7;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8630usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x644) as u32, global_2);
        let chosen_2: u32;
        if result_8 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_4 = read_u32(object_544 + 0x24) as usize;
            let result_9 = call3(method_4, (this + 0x544) as u32, 0x548, 0);
            chosen_2 = result_9;
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_8634usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_10 = method_call((this + 0x644) as u32, global_3);
            let chosen_3: u32;
            if result_10 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let method_5 = read_u32(object_544_2 + 0x24) as usize;
                let result_11 = call3(method_5, (this + 0x544) as u32, 0x549, 0);
                chosen_3 = result_11;
            } else {
                chosen_3 = result_10;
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
/// - Address: `0x80C3B8A0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c3b8a0(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_754 = read_u32(this + 0x754) as usize;
    let field_0 = read_u32(object_754);
    if field_0 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_0);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_85A8usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let field_acc = read_f32(this + 0xACC);
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, field_acc);
    }
    let global_2 = read_f32(platform::rel(0x80C5_859Cusize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u8(this + 0x348, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3B940` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3b940() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3B950` (`d_en_bossNP`), 216 bytes.
pub unsafe fn step_through_8006cde0_80c3b950(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_859Cusize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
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
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C6_FF34u32));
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
/// - Address: `0x80C3BC20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3bc20() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3BC30` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c3bc30(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_862Cusize));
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

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C3BE00` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c3be00(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_F9F4u32));
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C3D130` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c3d130(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C3D2C0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c3d3a0_80c3d2c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C3_D3A0usize), field_30);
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
/// - Address: `0x80C3D510` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c3d510(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3D8E0` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_800df180_80c3d8e0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C6_75E0u32), platform::rel(0x80C6_75CCu32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_75E0u32));
    write_u32(stack + 0x24, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x24) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_75E8u32));
    write_u32(stack + 0x1C, result_5);
    write_u32(stack + 0x20, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x20) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_75F0u32));
    write_u32(this + 0x6A8, result_7);
    write_u32(stack + 0x14, result_7);
    write_u32(stack + 0x18, result_2);
    call6(0x8016_6830, (this + 0x6AC) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0, 1);
    let field_6a8 = read_u32(this + 0x6A8);
    write_u32(stack + 0x28, field_6a8);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, (stack + 0x28) as u32, 0, 0);
    let result_10 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_7600u32));
    write_u32(stack + 0xC, result_10);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_14 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_7608u32));
    write_u32(stack + 8, result_14);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_17 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7618u32));
    write_u32(stack, result_17);
    write_u32(stack + 4, result_14);
    let result_18 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_18
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3DB00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3db00() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C3DB10` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c3db10() -> u32 {
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3DB20` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c3db20(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let global_2 = read_f32(platform::rel(0x80C5_8828usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8838usize));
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
/// - Address: `0x80C3DC60` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c3dc60(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let global_2 = read_f32(platform::rel(0x80C5_883Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8840usize));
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
/// - Address: `0x80C3DDA0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c3dda0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C3DDB0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c3ddb0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3DDC0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c3ddc0(arg3: u32, arg4: u32) -> u32 {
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
/// - Address: `0x80C3DE20` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c3de20(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C6_75B0usize));
    let global_2 = read_f32(platform::rel(0x80C6_75ACusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C6_75B8usize));
    let global_4 = read_f32(platform::rel(0x80C6_75B4usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C6_7550u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3DEC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3dec0() {
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C3DED0` (`d_en_bossNP`), 100 bytes.
pub unsafe fn call_80064680_80c3ded0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(0x11B, this as u32, 0, stack as u32, 0, 0, field_b0, field_ac);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x80C3DF40` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_80162d00_80c3df40(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result = call1(0x8016_2D00, field_770);
        chosen = result;
    }
    if chosen != 0 {
        write_u32(chosen.wrapping_add(0x460) as usize, 1);
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3DF90` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3df90() -> f32 {
    let global = read_f32(platform::rel(0x80C6_7570usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3DFB0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3dfb0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_7594usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3DFC0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3dfc0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_7596usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3DFD0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3dfd0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_7598usize)) as i16 as u32;
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3E080` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c3e080(this: usize) -> u32 {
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
        let global = read_u16(platform::rel(0x80C6_756Cusize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let global_2 = read_u16(platform::rel(0x80C6_756Eusize)) as i16 as u32;
        chosen_3 = global_2;
    }
    chosen_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3E120` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c3e120(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x28) as usize;
        let result_2 = call3(method_2, (this + 0x544) as u32, 0x57E, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544_2 + 0x28) as usize;
        let result_3 = call3(method_3, (this + 0x544) as u32, 0x57D, 0);
        chosen = result_3;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E230` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e230() -> u32 {
    let global = read_u16(platform::rel(0x80C6_756Ausize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E240` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e240() -> f32 {
    let global = read_f32(platform::rel(0x80C6_7584usize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C3E250` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c3e250(this: usize) {
    let global = read_f32(platform::rel(0x80C6_7588usize));
    write_f32(this + 0xACC, global);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E460` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e460() -> f32 {
    let global = read_f32(platform::rel(0x80C6_755Cusize));
    global
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E470` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c3e470(this: usize) {
    let global = read_f32(platform::rel(0x80C6_7574usize));
    write_f32(this, global);
    let global_2 = read_f32(platform::rel(0x80C6_7578usize));
    write_f32(this + 4, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_757Cusize));
    write_f32(this + 8, global_3);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E4A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e4a0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_7580usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E4B0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e4b0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_758Cusize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E5D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e5d0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_759Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C3E5E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c3e5e0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_75A0usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3E690` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3e690() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3E6A0` (`d_en_bossNP`), 212 bytes.
pub unsafe fn step_through_8006cde0_80c3e6a0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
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
            write_u32(this + 0x274, 0);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C6_FFBCu32));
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3E780` (`d_en_bossNP`), 252 bytes.
pub unsafe fn step_through_8023a0b0_80c3e780(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7658u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_3 = read_f32(platform::rel(0x80C5_883Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_8824usize));
    let field_7f3a77a8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80C5_8858u32))) as usize);
    let global_5 = read_f32(platform::rel(0x80C5_8860usize));
    write_f32(this + 0xE8, field_7f3a77a8);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    write_f32(this + 0x114, global_5);
    let method_call = platform::guest_fn!(0x800B_2EE0, fn(u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(3, platform::rel(0x80C5_8858u32), global_4, global_3, field_7f3a77a8);
    write_u32(this + 0x848, result_5.wrapping_add(3));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x528) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x55C) as usize;
    call1(method_2, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_3 = read_u32(object_544 + 0x24) as usize;
    let result_8 = call3(method_3, (this + 0x544) as u32, 0x4C7, 0);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3E880` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3e880() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3E890` (`d_en_bossNP`), 224 bytes.
pub unsafe fn step_through_80c3e370_80c3e890(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_2 = call1(platform::rel(0x80C3_E370usize), this as u32);
    if result_2 == 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        write_f32(this + 0xE8, global);
        write_f32(this + 0xF4, global);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global_2 = read_f32(platform::rel(0x80C5_8824usize));
    if field_ec < global_2 {
        let field_b0 = read_f32(this + 0xB0);
        let field_e9c = read_f32(this + 0xE9C);
        let global_3 = read_f32(platform::rel(0x80C5_8864usize));
        if (fsubs(f64::from(field_b0), f64::from(field_e9c))).abs() < global_3 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80C6_FFFCu32), (fsubs(f64::from(field_b0), f64::from(field_e9c))).abs(), field_b0);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3EA80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3ea80() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3EA90` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_80c3e360_80c3ea90(this: usize) -> u32 {
    call1(platform::rel(0x80C3_E360usize), this as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_3 = call1(platform::rel(0x80C3_E370usize), this as u32);
    if result_3 == 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global);
    }
    call1(0x8006_CD90, this as u32);
    call1(platform::rel(0x80C3_E400usize), this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let result_9 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
    if result_9 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global_2);
    }
    let field_e9c = read_f32(this + 0xE9C);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80C6_7560usize));
    let chosen: u32;
    if field_b0 >= fadds(f64::from(field_e9c), f64::from(global_3)) {
        let global_4 = read_u16(platform::rel(0x80C6_7568usize)) as i16 as u32;
        write_u32(this + 0xE78, global_4);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32) -> u32);
        let result_10 = method_call(this as u32, platform::rel(0x80C7_007Cu32), fadds(f64::from(field_e9c), f64::from(global_3)), field_e9c);
        chosen = result_10;
    } else {
        chosen = platform::rel(0x80C6_7550u32);
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3EB90` (`d_en_bossNP`), 272 bytes.
pub unsafe fn step_through_8023a0b0_80c3eb90(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7664u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_8868usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x580, 0);
    let field_848 = read_u32(this + 0x848);
    write_u32(this + 0x848, field_848.wrapping_sub(1));
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x24) as usize;
    call4(method_2, (this + 0x544) as u32, 0x4CA, 0, field_848);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8880usize));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8878usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8878usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_f32(this + 0xE90, global_3);
    write_f32(this + 0x11C, global_4);
    let global_6 = read_f32(platform::rel(0x80C6_7550usize));
    write_f32(this + 0xF4, (f64::from(fsubs(local_10, global_5)) * f64::from(global_6)) as f32);
    fsubs(local_10, global_5)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3ECA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3eca0() {
}

/// Runs 21 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3ECB0` (`d_en_bossNP`), 424 bytes.
pub unsafe fn step_through_80c3e360_80c3ecb0(this: usize) -> u32 {
    call1(platform::rel(0x80C3_E360usize), this as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let field_e78 = read_u32(this + 0xE78);
    write_u32(this + 0xE78, field_e78.wrapping_sub(1));
    let result_5 = call2(platform::rel(0x80C3_E370usize), this as u32, field_e78);
    if result_5 == 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global);
        let result_6 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        let field_348 = u32::from(read_u8(this + 0x348));
        if field_348 == result_6 {
            call1(0x8006_CD90, this as u32);
            call1(platform::rel(0x80C3_E400usize), this as u32);
            call1(0x8009_55F0, this as u32);
            let result_10 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
            if result_10 != 0 {
                let global_2 = read_f32(platform::rel(0x80C5_8824usize));
                write_f32(this + 0xE8, global_2);
            }
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0x4C4) as usize;
            let result_11 = call1(method_3, this as u32);
            call2(0x800A_A620, this as u32, result_11 as i16 as u32);
            let field_e9c = read_f32(this + 0xE9C);
            let field_b0 = read_f32(this + 0xB0);
            let global_3 = read_f32(platform::rel(0x80C6_7560usize));
            let chosen: u32;
            if field_b0 >= fadds(f64::from(field_e9c), f64::from(global_3)) {
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method_4 = read_u32(object_60_3 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32, f32) -> u32);
                let result_13 = method_call(this as u32, platform::rel(0x80C7_007Cu32), fadds(f64::from(field_e9c), f64::from(global_3)), field_e9c);
                chosen = result_13;
            } else {
                chosen = platform::rel(0x80C6_7550u32);
            }
            return chosen;
        }
        let field_f4 = read_f32(this + 0xF4);
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        write_f32(this + 0xF4, -field_f4);
        let global_4 = read_u16(platform::rel(0x80C6_7568usize)) as i16 as u32;
        write_u32(this + 0xE78, global_4);
    } else {
        let field_e78_2 = read_u32(this + 0xE78);
        if (field_e78_2 as i32) <= 0 {
            let result_14 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
            let field_348_2 = u32::from(read_u8(this + 0x348));
            if field_348_2 != result_14 {
                let field_f4_2 = read_f32(this + 0xF4);
                write_u8(this + 0x348, (field_348_2 ^ 1) as u8);
                write_f32(this + 0xF4, -field_f4_2);
            }
            let global_5 = read_u16(platform::rel(0x80C6_7568usize)) as i16 as u32;
            write_u32(this + 0xE78, global_5);
        }
    }
    call1(0x8006_CD90, this as u32);
    call1(platform::rel(0x80C3_E400usize), this as u32);
    call1(0x8009_55F0, this as u32);
    let result_18 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
    if result_18 != 0 {
        let global_6 = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global_6);
    }
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_4 + 0x4C4) as usize;
    let result_19 = call1(method_5, this as u32);
    call2(0x800A_A620, this as u32, result_19 as i16 as u32);
    let field_e9c_2 = read_f32(this + 0xE9C);
    let field_b0_2 = read_f32(this + 0xB0);
    let global_7 = read_f32(platform::rel(0x80C6_7560usize));
    let chosen_2: u32;
    if field_b0_2 >= fadds(f64::from(field_e9c_2), f64::from(global_7)) {
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_5 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_6, fn(u32, u32, f32, f32) -> u32);
        let result_21 = method_call(this as u32, platform::rel(0x80C7_007Cu32), fadds(f64::from(field_e9c_2), f64::from(global_7)), field_e9c_2);
        chosen_2 = result_21;
    } else {
        chosen_2 = platform::rel(0x80C6_7550u32);
    }
    chosen_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3EE60` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c3ee60(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7670u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8868usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    let field_f4 = read_f32(this + 0xF4);
    let global_3 = read_f32(platform::rel(0x80C5_8850usize));
    let global_4 = read_f32(platform::rel(0x80C5_8880usize));
    write_f32(this + 0x11C, global_4);
    write_f32(this + 0xF4, (f64::from(field_f4) * f64::from(global_3)) as f32);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3EF00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3ef00() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F130` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_8023a0b0_80c3f130(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7664u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_8868usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x580, 0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x4CA, 0);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8880usize));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8878usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8878usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_f32(this + 0xE90, global_3);
    write_f32(this + 0x11C, global_4);
    let global_6 = read_f32(platform::rel(0x80C6_7550usize));
    write_f32(this + 0xF4, (f64::from(fsubs(local_10, global_5)) * f64::from(global_6)) as f32);
    fsubs(local_10, global_5)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3F240` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3f240() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F250` (`d_en_bossNP`), 428 bytes.
pub unsafe fn step_through_80c3e360_80c3f250(this: usize) -> u32 {
    call1(platform::rel(0x80C3_E360usize), this as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let field_e94 = read_u32(this + 0xE94);
    let result_3 = call1(0x8005_F900, field_e94);
    let field_ac = read_f32(result_3.wrapping_add(0xAC) as usize);
    let field_ac_2 = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_E370usize), fn(u32, f32) -> u32);
    let result_4 = method_call(this as u32, field_ac);
    if result_4 == 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global);
    } else {
        let field_348 = u32::from(read_u8(this + 0x348));
        if field_348 != (((u32::from(field_ac >= field_ac_2)).leading_zeros()) >> 5) as i8 as u32 {
            let field_ac_3 = read_f32(result_3.wrapping_add(0xAC) as usize);
            let field_ac_4 = read_f32(this + 0xAC);
            let global_2 = read_f32(platform::rel(0x80C5_8828usize));
            if (fsubs(f64::from(field_ac_3), f64::from(field_ac_4))).abs() >= global_2 {
                let field_e8 = read_f32(this + 0xE8);
                let field_f4 = read_f32(this + 0xF4);
                write_u8(this + 0x348, (field_348 ^ 1) as u8);
                write_f32(this + 0xE8, -field_e8);
                write_f32(this + 0xF4, -field_f4);
            }
        }
    }
    call1(0x8006_CD90, this as u32);
    call1(platform::rel(0x80C3_E400usize), this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let result_10 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
    if result_10 != 0 {
        let global_3 = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global_3);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x4C4) as usize;
    let result_11 = call1(method_3, this as u32);
    call2(0x800A_A620, this as u32, result_11 as i16 as u32);
    let field_e9c = read_f32(this + 0xE9C);
    let field_b0 = read_f32(this + 0xB0);
    let global_4 = read_f32(platform::rel(0x80C6_7560usize));
    let chosen: u32;
    if field_b0 >= fadds(f64::from(field_e9c), f64::from(global_4)) {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32, f32) -> u32);
        let result_13 = method_call(this as u32, platform::rel(0x80C7_013Cu32), fadds(f64::from(field_e9c), f64::from(global_4)), field_e9c);
        chosen = result_13;
    } else {
        chosen = platform::rel(0x80C6_7550u32);
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F400` (`d_en_bossNP`), 300 bytes.
pub unsafe fn step_through_8023a0b0_80c3f400(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7664u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_8868usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x580, 0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x24) as usize;
    let result_6 = call3(method_2, (this + 0x544) as u32, 0x4CA, 0);
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32) -> f32);
    let result_7 = method_call(result_6);
    let field_ac = read_f32(this + 0xAC);
    if field_ac >= result_7 {
        write_u8(this + 0x348, 1);
    } else {
        write_u8(this + 0x348, 0);
    }
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8884usize));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8878usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8878usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_f32(this + 0xE90, global_3);
    write_f32(this + 0x11C, global_4);
    let global_6 = read_f32(platform::rel(0x80C6_7550usize));
    write_f32(this + 0xF4, (f64::from(fsubs(local_10, global_5)) * f64::from(global_6)) as f32);
    fsubs(local_10, global_5)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3F530` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3f530() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F540` (`d_en_bossNP`), 276 bytes.
pub unsafe fn step_through_80c3e360_80c3f540(this: usize) -> u32 {
    call1(platform::rel(0x80C3_E360usize), this as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_3 = call1(platform::rel(0x80C3_E370usize), this as u32);
    if result_3 == 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global);
    }
    call1(0x8006_CD90, this as u32);
    call1(platform::rel(0x80C3_E400usize), this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let result_9 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
    if result_9 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global_2);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x4C4) as usize;
    let result_10 = call1(method_3, this as u32);
    call2(0x800A_A620, this as u32, result_10 as i16 as u32);
    let field_e9c = read_f32(this + 0xE9C);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80C6_7560usize));
    let chosen: u32;
    if field_b0 >= fadds(f64::from(field_e9c), f64::from(global_3)) {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32, f32) -> u32);
        let result_12 = method_call(this as u32, platform::rel(0x80C7_013Cu32), fadds(f64::from(field_e9c), f64::from(global_3)), field_e9c);
        chosen = result_12;
    } else {
        chosen = platform::rel(0x80C6_7550u32);
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F660` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8023a0b0_80c3f660(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7670u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8868usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_886Cusize));
    let global_5 = read_f32(platform::rel(0x80C5_8888usize));
    write_f32(this + 0x11C, global_4);
    write_f32(this + 0x114, global_3);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_5);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3F700` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3f700() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F710` (`d_en_bossNP`), 304 bytes.
pub unsafe fn step_through_80c3e370_80c3f710(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let field_114 = read_f32(this + 0x114);
    let global = read_f32(platform::rel(0x80C5_888Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_8890usize));
    write_f32(this + 0x114, fsubs(f64::from(field_114), f64::from(global)));
    if fsubs(f64::from(field_114), f64::from(global)) < global_2 {
        write_f32(this + 0x114, global_2);
    }
    let method_call = platform::guest_fn!(platform::rel(0x80C3_E370usize), fn(u32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, fsubs(f64::from(field_114), f64::from(global)), field_114);
    if result_2 == 0 {
        let global_3 = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xE8, global_3);
        write_f32(this + 0xF4, global_3);
    }
    let field_ec = read_f32(this + 0xEC);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x4C4) as usize;
    let result_8 = call1(method_3, this as u32);
    let result_9 = call2(0x800A_A620, this as u32, result_8 as i16 as u32);
    let global_4 = read_f32(platform::rel(0x80C5_8824usize));
    let chosen: u32;
    if field_ec > global_4 {
        let field_ec_2 = read_f32(this + 0xEC);
        let chosen_2: u32;
        if field_ec_2 <= global_4 {
            write_f32(this + 0xE8, global_4);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_3 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32) -> u32);
            let result_10 = method_call(this as u32, platform::rel(0x80C7_017Cu32), global_4);
            chosen_2 = result_10;
        } else {
            chosen_2 = result_9;
        }
        chosen = chosen_2;
    } else {
        chosen = result_9;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3F8D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3f8d0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F8E0` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_8006cde0_80c3f8e0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    call3(0x8015_F4F0, (this + 0x102) as u32, 0, 0x600);
    let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_6 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let result_7 = call2(method_3, this as u32, platform::rel(0x80C7_01BCu32));
        chosen = result_7;
    } else {
        chosen = result_6;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3F990` (`d_en_bossNP`), 192 bytes.
pub unsafe fn step_through_8023a0b0_80c3f990(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7680u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let global_4 = read_f32(platform::rel(0x80C5_8860usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0x11C, global_3);
    write_f32(this + 0x114, global_4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x530) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_3);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x560) as usize;
    let result_6 = call1(method_2, this as u32);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3FA50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3fa50() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3FA60` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80c3fa60(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_2, this as u32, 0x8035_8284);
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Calls `0x800AC470`.
///
/// # Original (untabled)
/// - Address: `0x80C3FB00` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_800ac470_80c3fb00(this: usize) -> u32 {
    let result = call1(0x800A_C470, this as u32);
    write_u32(this + 0x360, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3FB40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3fb40() {
}

/// Calls the virtual method in slot `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x80C3FD50` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_slot_4a4_80c3fd50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4A4) as usize;
    let result = call1(method, this as u32);
    ((result as i16 as u32) as i32 >> 1) as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3FDD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3fdd0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3FDE0` (`d_en_bossNP`), 352 bytes.
pub unsafe fn step_through_8006cde0_80c3fde0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
    }
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
            if result_5 != 0 {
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
        let field_770 = read_u32(this + 0x770);
        let chosen: u32;
        if field_770 == 0 {
            chosen = 0;
        } else {
            let result_8 = call1(0x8016_2D00, field_770);
            chosen = result_8;
        }
        call2(0x800A_A6A0, this as u32, chosen);
        let result_10 = call1(0x800A_B700, this as u32);
        if result_10 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_3 + 0x4E8) as usize;
            call1(method_4, this as u32);
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_4 + 0x58C) as usize;
            call1(method_5, this as u32);
            let global_2 = read_f32(platform::rel(0x80C5_8824usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            method_call((this + 0x67C) as u32, 1, global_2);
            write_u32(this + 0x770, 0);
            write_u32(this + 0x360, 2);
            return;
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C3FFC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c3ffc0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C3FFD0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80c3ffd0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_2, this as u32, platform::rel(0x80C7_02FCu32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C40070` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_800ac7a0_80c40070(this: usize) -> u32 {
    call1(0x800A_C7A0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4CC) as usize;
    let result_2 = call1(method, this as u32);
    write_u32(this + 0x770, result_2);
    write_u32(this + 0x360, 1);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C400C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c400c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C40340` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c40340() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C40350` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80c40350(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_8898usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C7_033Cu32), global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C404E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c404e0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C404F0` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8006cde0_80c404f0(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80C7_037Cu32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C40590` (`d_en_bossNP`), 320 bytes.
pub unsafe fn step_through_8023a0b0_80c40590(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_76A0u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_76A0u32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_8824usize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C5_8820usize));
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x583, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let global_7 = read_f32(platform::rel(0x80C5_889Cusize));
    write_f32(this + 0xB4, global_7);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C406D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c406d0() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C406E0` (`d_en_bossNP`), 412 bytes.
pub unsafe fn step_through_8006cde0_80c406e0(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_88A0usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x644) as u32, global);
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_8820usize));
        let method_4 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544 + 0x24) as usize;
        call3(method_5, (this + 0x544) as u32, 0x584, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_88A4usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_3);
        if result_9 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_8820usize));
            let method_6 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_7 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_7, (this + 0x544) as u32, 0x585, 0);
        }
    }
    let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_12 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_8824usize));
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
/// - Address: `0x80C40880` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c40880(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_76B0u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_76B0u32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8824usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8820usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let field_120 = read_u32(this + 0x120);
    let global_5 = read_f32(platform::rel(0x80C5_8824usize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_5);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    write_u32(this + 0x360, 1);
    field_384 | 3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C40990` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c40990() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C409A0` (`d_en_bossNP`), 304 bytes.
pub unsafe fn step_through_8006cde0_80c409a0(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, global);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80C7_03FCu32));
        chosen = result_8;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_88A8usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_2);
        let chosen_2: u32;
        if result_9 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_5 = read_u32(object_544 + 0x24) as usize;
            let result_10 = call3(method_5, (this + 0x544) as u32, 0x586, 0);
            chosen_2 = result_10;
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_88ACusize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_11 = method_call((this + 0x644) as u32, global_3);
            let chosen_3: u32;
            if result_11 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let method_6 = read_u32(object_544_2 + 0x24) as usize;
                let result_12 = call3(method_6, (this + 0x544) as u32, 0x587, 0);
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
/// - Address: `0x80C40B70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c40b70() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C40B80` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c40b80(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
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
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C7_043Cu32));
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
/// - Address: `0x80C40E30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c40e30() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C40E40` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c40e40(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_88ECusize));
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
/// - Address: `0x80C41130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800adaf0_80c41130(arg3: u32) -> u32 {
    let result = call1(0x800A_DAF0, arg3);
    result
}

/// Stores to `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C41340` (`d_en_bossNP`), 28 bytes.
pub unsafe fn set_f4_80c41340(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_ea4 = read_f32((((this as u32).wrapping_add((field_348 ^ 1) << 2)).wrapping_add(0xEA4)) as usize);
    write_f32(this + 0xF4, field_ea4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C41360` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c41360() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C41370` (`d_en_bossNP`), 288 bytes.
pub unsafe fn step_through_8006cd90_80c41370(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x548) as usize;
    call1(method, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8824usize));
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
    let global_2 = read_f32(platform::rel(0x80C5_8824usize));
    let global_3 = read_f32(platform::rel(0x80C6_75A4usize));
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
        let result_7 = method_call(this as u32, platform::rel(0x80C6_7550u32), chosen, global_3);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_7)) as u16);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        call3(method_3, this as u32, 0x8035_85C4, 0x8042_C1A0);
    }
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C41560` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c41560() -> f32 {
    let global = read_f32(platform::rel(0x80C5_88F4usize));
    global
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C41570` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c41570() -> u32 {
    0
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C42890` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c42890(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C429A0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c42a80_80c429a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C4_2A80usize), field_30);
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
/// - Address: `0x80C42BF0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c42bf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C42F00` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_800df180_80c42f00(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C6_88B4u32), platform::rel(0x80C6_88A0u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_88B4u32));
    write_u32(stack + 0x24, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x24) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_88BCu32));
    write_u32(stack + 0x1C, result_5);
    write_u32(stack + 0x20, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x20) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_88C4u32));
    write_u32(this + 0x6A8, result_7);
    write_u32(stack + 0x14, result_7);
    write_u32(stack + 0x18, result_2);
    call6(0x8016_6830, (this + 0x6AC) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0, 1);
    let field_6a8 = read_u32(this + 0x6A8);
    write_u32(stack + 0x28, field_6a8);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, (stack + 0x28) as u32, 0, 0);
    let result_10 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_88D4u32));
    write_u32(stack + 0xC, result_10);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_14 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_88DCu32));
    write_u32(stack + 8, result_14);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_17 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_88ECu32));
    write_u32(stack, result_17);
    write_u32(stack + 4, result_14);
    let result_18 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_18
}

/// Calls `0x80C43900`.
///
/// # Original (untabled)
/// - Address: `0x80C43140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c43900_80c43140(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_3900usize), arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C43150` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c43150() -> u32 {
    1
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43160` (`d_en_bossNP`), 316 bytes.
pub unsafe fn step_through_80064af0_80c43160(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let global_2 = read_f32(platform::rel(0x80C5_8B04usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let global_4 = read_f32(platform::rel(0x80C5_8B14usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    let result_13 = call1(0x800A_A770, this as u32);
    result_13
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C432A0` (`d_en_bossNP`), 316 bytes.
pub unsafe fn step_through_80064af0_80c432a0(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let global_2 = read_f32(platform::rel(0x80C5_8B18usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let global_4 = read_f32(platform::rel(0x80C5_8B1Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x6D8) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x6D8) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x6D8) as u32, 0);
    let result_13 = call1(0x800A_A7B0, this as u32);
    result_13
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C433E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c433e0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C433F0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c433f0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43400` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c43400(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg4.wrapping_add(0x604));
    call3(0x8016_8180, arg4.wrapping_add(0x604), 0x11, stack as u32);
    let result_3 = call2(0x8016_F130, stack as u32, arg3);
    result_3
}

/// Calls `0x80098D80`.
///
/// # Original (untabled)
/// - Address: `0x80C43460` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_80098d80_80c43460(arg3: u32) -> u32 {
    call1(0x8009_8D80, arg3);
    let pointer = read_u32(0x8042_9F10) as usize;
    write_u32(pointer + 0x160, 2);
    pointer as u32
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80C43580` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_8008c380_80c43580(this: usize) -> u32 {
    let field_83e = u32::from(read_u8(this + 0x83E));
    if field_83e == 0 {
        return this as u32;
    }
    let result = call1(0x8008_C380, (this + 0x79C) as u32);
    result
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C435A0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn call_80064680_80c435a0(this: usize) -> u32 {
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
    let result = method_call(0x106, this as u32, field_764 | 0x310, stack as u32, 0, 0, field_b0, field_ac);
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
/// - Address: `0x80C43610` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80162d00_80c43610(this: usize) -> u32 {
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
/// - Address: `0x80C43660` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c43660() -> f32 {
    let global = read_f32(platform::rel(0x80C5_8AC0usize));
    global
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43700` (`d_en_bossNP`), 216 bytes.
pub unsafe fn step_through_800b2ee0_80c43700(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_85C4);
    if result_2 != 0 {
        write_u32(this + 0x848, 0);
    } else {
        let result_3 = call1(0x800B_2EE0, 3);
        write_u32(this + 0x848, result_3.wrapping_add(2));
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_4 = method_call(this as u32);
    let field_848 = read_u32(this + 0x848);
    write_f32(this + 0x114, result_4);
    let chosen: u32;
    if (field_848 as i32) > (1u32 as i32) {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_5 = call2(method_4, this as u32, 0x8035_8144);
        chosen = result_5;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_3 + 0xD4) as usize;
        let result_6 = call2(method_5, this as u32, 0x8035_81C4);
        chosen = result_6;
    }
    chosen
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C437E0` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_8006d090_80c437e0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_8B04usize));
    let global_2 = read_f32(platform::rel(0x80C5_8B00usize));
    let global_3 = read_f32(platform::rel(0x80C5_8B28usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_89C0u32), platform::rel(0x80C5_89B0u32), platform::rel(0x80C5_89D0u32), global, global_2);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C43820` (`d_en_bossNP`), 56 bytes.
pub unsafe fn call_8006d090_80c43820(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_8B2Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_8B00usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global);
    write_f32(this + 0x170, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_89F0u32), platform::rel(0x80C5_89E0u32), platform::rel(0x80C5_8A08u32), global_2);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43970` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c43970(this: usize) -> u32 {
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

/// Returns 60.
///
/// # Original (untabled)
/// - Address: `0x80C439F0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_60_80c439f0() -> u32 {
    0x3C
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C43A00` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c43a00() -> f32 {
    let global = read_f32(platform::rel(0x80C5_8AF0usize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C43A10` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c43a10(this: usize) {
    let global = read_f32(platform::rel(0x80C5_8AF4usize));
    write_f32(this + 0xACC, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43A30` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c43a30(this: usize) -> f32 {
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
        let global = read_f32(platform::rel(0x80C5_8AB0usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8AB4usize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C43AD0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c43ad0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C5_8AD0usize));
    let global_2 = read_f32(platform::rel(0x80C5_8AD4usize));
    let global_3 = read_f32(platform::rel(0x80C5_8AD8usize));
    write_f32(this, global);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global_3);
    global_2
}

/// Returns 30.
///
/// # Original (untabled)
/// - Address: `0x80C43B00` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_30_80c43b00() -> u32 {
    0x1E
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x80C43B10` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_8192_80c43b10() -> u32 {
    0x2000
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43CA0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c43ca0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_88FCu32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C43F50` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_801690e0_80c43f50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_8B34usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x644) as u32, global);
    let chosen: u32;
    if result != 0 {
        call3(0x8016_8230, (this + 0x604) as u32, 7, stack as u32);
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80C5_8B30usize));
        write_f32(stack + 4, field_b0);
        write_f32(stack + 8, global_2);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(platform::rel(0x80C6_8928u32), 0, stack as u32, 0, 0, field_b0);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44090` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c44090(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x28) as usize;
        let result_2 = call3(method_2, (this + 0x544) as u32, 0x572, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544_2 + 0x28) as usize;
        let result_3 = call3(method_3, (this + 0x544) as u32, 0x571, 0);
        chosen = result_3;
    }
    chosen
}

/// Calls `0x800ABB80`.
///
/// # Original (untabled)
/// - Address: `0x80C44190` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb80_80c44190(arg3: u32) -> u32 {
    let result = call1(0x800A_BB80, arg3);
    result
}

/// Calls `0x800ABB90`.
///
/// # Original (untabled)
/// - Address: `0x80C441A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb90_80c441a0(arg3: u32) -> u32 {
    let result = call1(0x800A_BB90, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C441B0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn step_through_800abdb0_80c441b0(this: usize) -> u32 {
    call1(0x800A_BDB0, this as u32);
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let global = read_f32(platform::rel(0x80C5_8B40usize));
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call1(method, object_5f8 as u32);
    let chosen: f32;
    if result_2 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8B38usize));
        chosen = global_2;
    } else {
        chosen = global;
    }
    let method_call = platform::guest_fn!(platform::rel(0x80C4_3B20usize), fn(u32, f32) -> u32);
    let result_3 = method_call(this as u32, chosen);
    result_3
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C44230` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c44230(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44240` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c44240(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let field_ec = read_f32(this + 0xEC);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    call1(0x800A_A150, this as u32);
    call2(0x800A_A620, this as u32, 0x400);
    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    if field_ec > global {
        let field_ec_2 = read_f32(this + 0xEC);
        if field_ec_2 <= global {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80C7_0504u32), global);
        }
    }
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80C44310` (`d_en_bossNP`), 32 bytes.
pub unsafe fn copy_into_e8_80c44310(this: usize) {
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x500, 0xA);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44330` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44330() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C44340` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_slot_d4_80c44340(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x1990) as u16);
    if field_500 != 0 {
        return this as u32;
    }
    write_u16(this + 0x100, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C7_0544u32));
    result
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80C44380` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_500_80c44380(this: usize) {
    write_u16(this + 0x500, 5);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44390` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44390() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C443A0` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_slot_d4_80c443a0(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C7_0584u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C443D0` (`d_en_bossNP`), 156 bytes.
pub unsafe fn step_through_8023a0b0_80c443d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_8938u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let global_4 = read_f32(platform::rel(0x80C5_8B44usize));
    let global_5 = read_f32(platform::rel(0x80C5_8B48usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xF8, global_5);
    result_4
}

/// Calls the virtual method in slot `+0x4B4`.
///
/// # Original (untabled)
/// - Address: `0x80C44470` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_slot_4b4_80c44470(this: usize) {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    write_f32(this + 0x114, result);
    let global = read_f32(platform::rel(0x80C5_8B4Cusize));
    write_f32(this + 0xF8, global);
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C444C0` (`d_en_bossNP`), 176 bytes.
pub unsafe fn step_through_8006cde0_80c444c0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C4_3E90usize), this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xEC, global);
        call1(platform::rel(0x80C4_3EF0usize), this as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x24) as usize;
        call3(method_2, (this + 0x544) as u32, 0x50A, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_8 = call2(method_3, this as u32, platform::rel(0x80C7_05C4u32));
        chosen = result_8;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44650` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44650() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44660` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8006cde0_80c44660(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xEC, global);
    }
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        call2(method_2, this as u32, 0x8035_8284);
    }
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C44760` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c44760(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Stores 3 fields, starting at `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C448D0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn copy_into_f4_80c448d0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_e8 = read_f32(this + 0xE8);
    write_u32(stack + 4, 0x2Du32 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8B20usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8B20usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_2 = read_f32(platform::rel(0x80C5_8B00usize));
    write_f32(this + 0xF4, global_2);
    write_u16(this + 0x104, 0);
    write_f32(this + 0x11C, (f64::from(field_e8.abs()) / f64::from(fsubs(local_8, global))) as f32);
    fsubs(local_8, global)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44930` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44930() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44940` (`d_en_bossNP`), 328 bytes.
pub unsafe fn step_through_8006cd90_80c44940(this: usize) -> u32 {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        let field_e8 = read_f32(this + 0xE8);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        write_f32(this + 0xE8, -field_e8);
    }
    call2(platform::rel(0x80C4_3D10usize), this as u32, 0);
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0xAC0, field_ac0.wrapping_sub(0x60) as u16);
    if ((field_ac0.wrapping_sub(0x60) as i16 as u32) as i32) < (0xE00u32 as i32) {
        write_u16(this + 0xAC0, 0xE00);
    }
    let field_e8_2 = read_f32(this + 0xE8);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
    let global_2 = read_f32(platform::rel(0x80C5_8ACCusize));
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0_2) as u16);
    let chosen: u32;
    if field_e8_2.abs() < global_2 {
        let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xE8, global_3);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
        let result_7 = method_call(this as u32, (this + 0xAC) as u32, field_e8_2.abs());
        write_u8(this + 0x348, result_7 as u8);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x520) as usize;
        let result_8 = call1(method, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as u16);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_9 = call3(method_2, this as u32, 0x8035_85C4, 0x8042_C1A0);
        chosen = result_9;
    } else {
        chosen = platform::rel(0x80C5_8A90u32);
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44A90` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c44a90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_8954u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    write_u8(this + 0x432, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let global_4 = read_f32(platform::rel(0x80C5_8B54usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_3);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x598) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
    method_call(this as u32, global_3);
    let result_7 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_7 as u8);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x520) as usize;
    let result_8 = call1(method_3, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(this + 0x794, 1);
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as u16);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44BA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44ba0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44BB0` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80c44bb0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_8B58usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C7_0744u32), global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44D40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44d40() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44D50` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8006cde0_80c44d50(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80C7_0784u32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44DF0` (`d_en_bossNP`), 320 bytes.
pub unsafe fn step_through_8023a0b0_80c44df0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_896Cu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_896Cu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_8B00usize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C5_8AFCusize));
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x577, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let global_7 = read_f32(platform::rel(0x80C5_8B5Cusize));
    write_f32(this + 0xB4, global_7);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C44F30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c44f30() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C44F40` (`d_en_bossNP`), 412 bytes.
pub unsafe fn step_through_8006cde0_80c44f40(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8B38usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x644) as u32, global);
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_8AFCusize));
        let method_4 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544 + 0x24) as usize;
        call3(method_5, (this + 0x544) as u32, 0x578, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_8B60usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_3);
        if result_9 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_8AFCusize));
            let method_6 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_7 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_7, (this + 0x544) as u32, 0x579, 0);
        }
    }
    let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_12 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_8B00usize));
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
/// - Address: `0x80C450E0` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c450e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_897Cu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_897Cu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8B00usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8AFCusize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let field_120 = read_u32(this + 0x120);
    let global_5 = read_f32(platform::rel(0x80C5_8B00usize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_5);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    write_u32(this + 0x360, 1);
    field_384 | 3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C451F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c451f0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C45200` (`d_en_bossNP`), 244 bytes.
pub unsafe fn step_through_8006cde0_80c45200(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8B00usize));
        write_f32(this + 0xEC, global);
    }
    let result_6 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_6 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        call2(method_3, this as u32, platform::rel(0x80C7_0804u32));
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8B64usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x644) as u32, global_2);
        if result_8 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_4 = read_u32(object_544 + 0x24) as usize;
            call3(method_4, (this + 0x544) as u32, 0x57A, 0);
        }
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_2 + 0x584) as usize;
    let result_10 = call1(method_5, this as u32);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C45300` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c45300(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_754 = read_u32(this + 0x754) as usize;
    let field_0 = read_u32(object_754);
    if field_0 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_0);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_8B08usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let field_acc = read_f32(this + 0xACC);
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, field_acc);
    }
    let global_2 = read_f32(platform::rel(0x80C5_8B00usize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u8(this + 0x348, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C453A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c453a0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C453B0` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c453b0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8B00usize));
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
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C7_0844u32));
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
/// - Address: `0x80C45670` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c45670() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C45680` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c45680(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_8B60usize));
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
/// - Address: `0x80C46450` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c46450(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C46560` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c46640_80c46560(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C4_6640usize), field_30);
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
/// - Address: `0x80C467B0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c467b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C46B10` (`d_en_bossNP`), 380 bytes.
pub unsafe fn step_through_800df180_80c46b10(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C6_9950u32), platform::rel(0x80C6_9940u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_9950u32));
    write_u32(stack + 0x1C, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_9954u32));
    write_u32(stack + 0x14, result_5);
    write_u32(stack + 0x18, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_995Cu32));
    write_u32(stack + 0xC, result_7);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_11 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_9964u32));
    write_u32(stack + 8, result_11);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_14 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_9970u32));
    write_u32(stack, result_14);
    write_u32(stack + 4, result_11);
    let result_15 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_15
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C46C90` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_80c473f0_80c46c90(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_e94 = read_u32(this + 0xE94);
    if (field_e94 as i32) > 0 {
        write_u32(this + 0xE94, field_e94.wrapping_sub(1));
        if field_e94.wrapping_sub(1) == 0 {
            call1(platform::rel(0x80C4_73F0usize), this as u32);
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80C473F0`.
///
/// # Original (untabled)
/// - Address: `0x80C46D00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c473f0_80c46d00(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_73F0usize), arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C46D20` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c46d20(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let global_2 = read_f32(platform::rel(0x80C5_8D38usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    let global_4 = read_f32(platform::rel(0x80C5_8D4Cusize));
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
/// - Address: `0x80C46E60` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c46e60(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let global_2 = read_f32(platform::rel(0x80C5_8D50usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    let global_4 = read_f32(platform::rel(0x80C5_8D54usize));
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
/// - Address: `0x80C46FA0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c46fa0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C46FB0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c46fb0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C46FC0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c46fc0(arg3: u32, arg4: u32) -> u32 {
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
/// - Address: `0x80C47020` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c47020(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C6_9920usize));
    let global_2 = read_f32(platform::rel(0x80C6_991Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C6_9928usize));
    let global_4 = read_f32(platform::rel(0x80C6_9924usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C6_98B8u32)
}

/// Stores 8 fields, starting at `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C470C0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn copy_into_14_80c470c0(this: usize) -> u32 {
    let object_754 = read_u32(this + 0x754) as usize;
    if (object_754 as u32) == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C6_98B8usize));
    write_f32(object_754 + 0x14, global);
    let object_754_2 = read_u32(this + 0x754) as usize;
    let global_2 = read_f32(platform::rel(0x80C6_98BCusize));
    write_f32(object_754_2 + 0x18, global_2);
    let object_754_3 = read_u32(this + 0x754) as usize;
    let global_3 = read_f32(platform::rel(0x80C6_98C0usize));
    write_f32(object_754_3 + 0x1C, global_3);
    let object_754_4 = read_u32(this + 0x754) as usize;
    let global_4 = read_f32(platform::rel(0x80C6_98C4usize));
    write_f32(object_754_4 + 0x20, global_4);
    let object_754_5 = read_u32(this + 0x754) as usize;
    let global_5 = read_f32(platform::rel(0x80C6_98C8usize));
    write_f32(object_754_5 + 0x24, global_5);
    let object_754_6 = read_u32(this + 0x754) as usize;
    let global_6 = read_f32(platform::rel(0x80C6_98CCusize));
    write_f32(object_754_6 + 0x28, global_6);
    let object_754_7 = read_u32(this + 0x754) as usize;
    let global_7 = read_f32(platform::rel(0x80C6_98D0usize));
    write_f32(object_754_7 + 0x2C, global_7);
    let object_754_8 = read_u32(this + 0x754) as usize;
    let global_8 = read_f32(platform::rel(0x80C6_98D4usize));
    write_f32(object_754_8 + 0x30, global_8);
    object_754_8 as u32
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C47140` (`d_en_bossNP`), 104 bytes.
pub unsafe fn call_80064680_80c47140(this: usize) -> u32 {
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
    let result = method_call(0x106, this as u32, field_764 | 0x100, stack as u32, 0, 0, field_b0, field_ac);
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
/// - Address: `0x80C471B0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80162d00_80c471b0(this: usize) -> u32 {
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
/// - Address: `0x80C47200` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c47200() -> f32 {
    let global = read_f32(platform::rel(0x80C6_98E8usize));
    global
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C472A0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c472a0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_9920usize));
    let global_2 = read_f32(platform::rel(0x80C6_991Cusize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_9928usize));
    let global_4 = read_f32(platform::rel(0x80C6_9924usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8C74u32), platform::rel(0x80C5_8C68u32), platform::rel(0x80C5_8C80u32), platform::rel(0x80C6_98B8u32), global_3);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C472F0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c472f0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_9930usize));
    let global_2 = read_f32(platform::rel(0x80C6_992Cusize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_9938usize));
    let global_4 = read_f32(platform::rel(0x80C6_9934usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8C98u32), platform::rel(0x80C5_8C8Cu32), platform::rel(0x80C5_8CB0u32), platform::rel(0x80C6_98B8u32), global_3);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80C47460` (`d_en_bossNP`), 48 bytes.
pub unsafe fn test_state_80c47460(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let field_4 = read_u32(object_5f8 + 4);
    if (field_4 as i32) > (3u32 as i32) {
        let global = read_u16(platform::rel(0x80C6_98E2usize)) as i16 as u32;
        return global;
    }
    let global_2 = read_u16(platform::rel(0x80C6_98E4usize)) as i16 as u32;
    global_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C47490` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c47490() -> u32 {
    let global = read_u16(platform::rel(0x80C6_98E0usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C474A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c474a0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_9900usize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C474B0` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c474b0(this: usize) {
    let global = read_f32(platform::rel(0x80C6_9904usize));
    write_f32(this + 0xACC, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C474D0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c474d0(this: usize) -> f32 {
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
        let global = read_f32(platform::rel(0x80C6_98D8usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C6_98DCusize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C47570` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c47570(this: usize) {
    let global = read_f32(platform::rel(0x80C6_98F0usize));
    write_f32(this, global);
    let global_2 = read_f32(platform::rel(0x80C6_98F4usize));
    write_f32(this + 4, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_98F8usize));
    write_f32(this + 8, global_3);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C475A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c475a0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_98FCusize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C475B0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c475b0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_9908usize)) as i16 as u32;
    global
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47630` (`d_en_bossNP`), 160 bytes.
pub unsafe fn step_through_virtual_80c47630(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80C7_09C4u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544 + 0x24) as usize;
        let result_3 = call3(method_3, (this + 0x544) as u32, 0x507, 0);
        chosen = result_3;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544_2 + 0x24) as usize;
        let result_4 = call3(method_4, (this + 0x544) as u32, 0x505, 0);
        chosen = result_4;
    }
    chosen
}

/// Stores 4 fields, starting at `+0x7B8`.
///
/// # Original (untabled)
/// - Address: `0x80C47860` (`d_en_bossNP`), 52 bytes.
pub unsafe fn copy_into_7b8_80c47860(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80C5_8D68usize));
    let global_2 = read_f32(platform::rel(0x80C5_8D6Cusize));
    let field_7f3a72a0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80C5_8D60u32))) as usize);
    write_f32(this + 0x7B8, field_7f3a72a0);
    write_f32(this + 0x7BC, global);
    write_f32(this + 0x7C0, global_2);
    write_f32(this + 0x7C4, global);
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C478A0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800abdb0_80c478a0(this: usize) -> u32 {
    call1(0x800A_BDB0, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_2 = call3(method, (this + 0x544) as u32, 0x45B, 0);
    result_2
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C478F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c478f0(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47900` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c47900(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let field_ec = read_f32(this + 0xEC);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    call1(0x800A_A150, this as u32);
    call2(0x800A_A620, this as u32, 0x400);
    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    if field_ec > global {
        let field_ec_2 = read_f32(this + 0xEC);
        if field_ec_2 <= global {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80C7_0884u32), global);
        }
    }
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80C479D0` (`d_en_bossNP`), 32 bytes.
pub unsafe fn copy_into_e8_80c479d0(this: usize) {
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x500, 0xA);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C479F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c479f0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C47A00` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_slot_d4_80c47a00(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x1990) as u16);
    if field_500 != 0 {
        return this as u32;
    }
    write_u16(this + 0x100, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C7_08C4u32));
    result
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80C47A40` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_500_80c47a40(this: usize) {
    write_u16(this + 0x500, 5);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C47A50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c47a50() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C47A60` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_slot_d4_80c47a60(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C7_0904u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47A90` (`d_en_bossNP`), 156 bytes.
pub unsafe fn step_through_8023a0b0_80c47a90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_998Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    let global_4 = read_f32(platform::rel(0x80C5_8D70usize));
    let global_5 = read_f32(platform::rel(0x80C5_8D74usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xF8, global_5);
    result_4
}

/// Calls the virtual method in slot `+0x4B4`.
///
/// # Original (untabled)
/// - Address: `0x80C47B30` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_slot_4b4_80c47b30(this: usize) {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    write_f32(this + 0x114, result);
    let global = read_f32(platform::rel(0x80C5_8D78usize));
    write_f32(this + 0xF8, global);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47B80` (`d_en_bossNP`), 200 bytes.
pub unsafe fn step_through_8006cde0_80c47b80(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let object_fbc = read_u32(this + 0xFBC) as usize;
    let method_2 = read_u32(object_fbc + 0xA0) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0xFBC) as u32, platform::rel(0x80C6_9998u32), 0, stack as u32, 0, 0, field_b0, field_ac);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80C7_0944u32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47C50` (`d_en_bossNP`), 300 bytes.
pub unsafe fn step_through_8023a0b0_80c47c50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_99A4u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let global_4 = read_u32(0x8042_A008);
    call5(0x800D_8C60, global_4, 0, 1, 0, 0);
    call1(platform::rel(0x80C4_7340usize), this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 4, field_ac);
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80C5_E204u32), 0, (stack + 4) as u32, 0, 0, field_b0, field_b4);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x50A, 0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x45D, 0);
    let global_5 = u32::from(read_u16(platform::rel(0x80C6_98EEusize)));
    write_u16(this + 0x500, global_5 as u16);
    platform::rel(0x80C6_98B8u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C47D80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c47d80() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47D90` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8006cde0_80c47d90(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        call2(method_2, this as u32, 0x8035_8284);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C47F30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c47f30() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C47F40` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80c47f40(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_8D80usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C7_0B04u32), global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48050` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48050() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48060` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c48060(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x5DC) as usize;
    call1(method_2, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x57C) as usize;
    call1(method_3, this as u32);
    let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_6 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80C7_0A44u32));
        chosen = result_8;
    } else {
        chosen = result_7;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48120` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c48120(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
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
/// - Address: `0x80C481A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c481a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C481B0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8006cde0_80c481b0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48220` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8023a0b0_80c48220(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_c = read_u32(object_760 + 0xC);
    if field_c != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_c);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, global_2);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x580) as usize;
    let result_5 = call1(method, this as u32);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C482B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c482b0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C482C0` (`d_en_bossNP`), 208 bytes.
pub unsafe fn step_through_8006cde0_80c482c0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x5E0) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x558) as usize;
    call1(method_3, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x580) as usize;
    call1(method_4, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_7 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_7 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
    let result_8 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_8 != 0 {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0xD4) as usize;
        let result_9 = call2(method_5, this as u32, platform::rel(0x80C7_0AC4u32));
        chosen = result_9;
    } else {
        chosen = result_8;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48420` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48420() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48430` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8006cde0_80c48430(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C484A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c484a0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_990Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C484B0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c484b0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_9910usize));
    global
}

/// Calls `0x800ADAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C486F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800adaf0_80c486f0(arg3: u32) -> u32 {
    let result = call1(0x800A_DAF0, arg3);
    result
}

/// Stores to `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C48900` (`d_en_bossNP`), 28 bytes.
pub unsafe fn set_f4_80c48900(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e7c = read_f32((((this as u32).wrapping_add((field_348 ^ 1) << 2)).wrapping_add(0xE7C)) as usize);
    write_f32(this + 0xF4, field_e7c);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48920` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48920() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48930` (`d_en_bossNP`), 288 bytes.
pub unsafe fn step_through_8006cd90_80c48930(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x548) as usize;
    call1(method, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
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
    let global_2 = read_f32(platform::rel(0x80C5_8D34usize));
    let global_3 = read_f32(platform::rel(0x80C6_9914usize));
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
        let result_7 = method_call(this as u32, platform::rel(0x80C6_98B8u32), chosen, global_3);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_7)) as u16);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        call3(method_3, this as u32, 0x8035_85C4, 0x8042_C1A0);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48B00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48b00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48B10` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_8006cde0_80c48b10(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_5 = call2(method_2, this as u32, platform::rel(0x80C7_0B44u32));
        chosen = result_5;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48BA0` (`d_en_bossNP`), 256 bytes.
pub unsafe fn step_through_8023a0b0_80c48ba0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_99CCu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    write_f32(this + 0xE8, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8D30usize));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_4);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x52D, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x59C) as usize;
    let result_7 = call1(method_3, this as u32);
    let global_5 = read_f32(platform::rel(0x80C5_8D94usize));
    write_f32(this + 0xB4, global_5);
    write_u32(this + 0x360, 1);
    result_7
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48CA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48ca0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48CB0` (`d_en_bossNP`), 388 bytes.
pub unsafe fn step_through_8006cde0_80c48cb0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x59C) as usize;
    call1(method, this as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80C5_8D98usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x644) as u32, global);
    if result_5 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
        let method_3 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544 + 0x24) as usize;
        call3(method_4, (this + 0x544) as u32, 0x52E, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_8D9Cusize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x644) as u32, global_3);
        if result_8 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_8D30usize));
            let method_5 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_5, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_6 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_6, (this + 0x544) as u32, 0x52F, 0);
        }
    }
    let result_11 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_11 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_8D34usize));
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48E40` (`d_en_bossNP`), 192 bytes.
pub unsafe fn step_through_8023a0b0_80c48e40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_99DCu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8D34usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8D30usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let field_120 = read_u32(this + 0x120);
    let global_3 = read_f32(platform::rel(0x80C5_8D34usize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x584) as usize;
    let result_5 = call2(method, this as u32, field_120 | 8);
    write_u32(this + 0x360, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C48F00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c48f00() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C48F10` (`d_en_bossNP`), 284 bytes.
pub unsafe fn step_through_8006cde0_80c48f10(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80C7_0BC4u32));
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_8DA0usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_7 = method_call((this + 0x644) as u32, global_2);
        if result_7 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_3 = read_u32(object_544 + 0x24) as usize;
            call3(method_3, (this + 0x544) as u32, 0x530, 0);
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_8DA4usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_9 = method_call((this + 0x644) as u32, global_3);
            if result_9 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let method_4 = read_u32(object_544_2 + 0x24) as usize;
                call3(method_4, (this + 0x544) as u32, 0x531, 0);
            }
        }
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_2 + 0x584) as usize;
    let result_11 = call1(method_5, this as u32);
    result_11
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C49030` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c49030(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_754 = read_u32(this + 0x754) as usize;
    let field_0 = read_u32(object_754);
    if field_0 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_0);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_8DA8usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let field_acc = read_f32(this + 0xACC);
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, field_acc);
    }
    let global_2 = read_f32(platform::rel(0x80C5_8D34usize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u8(this + 0x348, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C490D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c490d0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C490E0` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c490e0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8D34usize));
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
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C7_0C04u32));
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
/// - Address: `0x80C493A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c493a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C493B0` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c493b0(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_8D9Cusize));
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
/// - Address: `0x80C4A450` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c4a450(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C4A590` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c4a670_80c4a590(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C4_A670usize), field_30);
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
/// - Address: `0x80C4A7E0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c4a7e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4ACF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4acf0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C4AD00` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c4ad00() -> u32 {
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4AD10` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c4ad10(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    let global_2 = read_f32(platform::rel(0x80C5_8F90usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8F78usize));
    let global_4 = read_f32(platform::rel(0x80C5_8F94usize));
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
/// - Address: `0x80C4AE50` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c4ae50(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    let global_2 = read_f32(platform::rel(0x80C5_8F98usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8F78usize));
    let global_4 = read_f32(platform::rel(0x80C5_8F9Cusize));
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
/// - Address: `0x80C4AF90` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c4af90(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C4AFA0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c4afa0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4AFB0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c4afb0(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg4.wrapping_add(0x604));
    call3(0x8016_8180, arg4.wrapping_add(0x604), 0x13, stack as u32);
    let result_3 = call2(0x8016_F130, stack as u32, arg3);
    result_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B010` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80168400_80c4b010(arg3: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg3.wrapping_add(0x604));
    call3(0x8016_8180, arg3.wrapping_add(0x604), 8, (stack + 0x10) as u32);
    let result_3 = call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    result_3
}

/// Stores 8 fields, starting at `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C4B060` (`d_en_bossNP`), 116 bytes.
pub unsafe fn copy_into_14_80c4b060(this: usize) -> u32 {
    let object_754 = read_u32(this + 0x754) as usize;
    if (object_754 as u32) == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C6_AAA8usize));
    write_f32(object_754 + 0x14, global);
    let object_754_2 = read_u32(this + 0x754) as usize;
    let global_2 = read_f32(platform::rel(0x80C6_AAACusize));
    write_f32(object_754_2 + 0x18, global_2);
    let object_754_3 = read_u32(this + 0x754) as usize;
    let global_3 = read_f32(platform::rel(0x80C6_AAB0usize));
    write_f32(object_754_3 + 0x1C, global_3);
    let object_754_4 = read_u32(this + 0x754) as usize;
    let global_4 = read_f32(platform::rel(0x80C6_AAB4usize));
    write_f32(object_754_4 + 0x20, global_4);
    let object_754_5 = read_u32(this + 0x754) as usize;
    let global_5 = read_f32(platform::rel(0x80C6_AAB8usize));
    write_f32(object_754_5 + 0x24, global_5);
    let object_754_6 = read_u32(this + 0x754) as usize;
    let global_6 = read_f32(platform::rel(0x80C6_AABCusize));
    write_f32(object_754_6 + 0x28, global_6);
    let object_754_7 = read_u32(this + 0x754) as usize;
    let global_7 = read_f32(platform::rel(0x80C6_AAC0usize));
    write_f32(object_754_7 + 0x2C, global_7);
    let object_754_8 = read_u32(this + 0x754) as usize;
    let global_8 = read_f32(platform::rel(0x80C6_AAC4usize));
    write_f32(object_754_8 + 0x30, global_8);
    object_754_8 as u32
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B180` (`d_en_bossNP`), 176 bytes.
pub unsafe fn step_through_800a9090_80c4b180(this: usize) -> u32 {
    let result = call1(0x800A_9090, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x80C7_0D4Cu32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_3) | result_3) >> 31 != 0 {
            let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
            let result_4 = method_call((this + 0x644) as u32);
            let global = read_f32(platform::rel(0x80C5_8FA0usize));
            if !(result_4 >= global) {
                return 1;
            }
            let global_2 = read_f32(platform::rel(0x80C5_8FA4usize));
            if !(result_4 < global_2) {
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

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x80C4B2D0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_80162d00_80c4b2d0(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result = call1(0x8016_2D00, field_770);
        chosen = result;
    }
    if chosen != 0 {
        write_u32(chosen.wrapping_add(0x530) as usize, 1);
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B320` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c4b320() -> f32 {
    let global = read_f32(platform::rel(0x80C6_AAD8usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4B330` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4b330() {
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C4B340` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c4b340(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_AB04usize));
    let global_2 = read_f32(platform::rel(0x80C6_AB00usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_AB0Cusize));
    let global_4 = read_f32(platform::rel(0x80C6_AB08usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8EBCu32), platform::rel(0x80C5_8EB0u32), platform::rel(0x80C5_8EC8u32), platform::rel(0x80C6_AAA8u32), global_3);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C4B390` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c4b390(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_AB14usize));
    let global_2 = read_f32(platform::rel(0x80C6_AB10usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_AB1Cusize));
    let global_4 = read_f32(platform::rel(0x80C6_AB18usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8EE0u32), platform::rel(0x80C5_8ED4u32), platform::rel(0x80C5_8EF8u32), platform::rel(0x80C6_AAA8u32), global_3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B3E0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c4b3e0(this: usize) -> u32 {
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
        let global = read_u16(platform::rel(0x80C6_AAD2usize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let global_2 = read_u16(platform::rel(0x80C6_AAD4usize)) as i16 as u32;
        chosen_3 = global_2;
    }
    chosen_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B480` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c4b480() -> u32 {
    let global = read_u16(platform::rel(0x80C6_AAD0usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B490` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c4b490() -> f32 {
    let global = read_f32(platform::rel(0x80C6_AAECusize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C4B4A0` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c4b4a0(this: usize) {
    let global = read_f32(platform::rel(0x80C6_AAF0usize));
    write_f32(this + 0xACC, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B4C0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c4b4c0(this: usize) -> f32 {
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
        let global = read_f32(platform::rel(0x80C6_AAC8usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C6_AACCusize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B560` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c4b560(this: usize) {
    let global = read_f32(platform::rel(0x80C6_AADCusize));
    write_f32(this, global);
    let global_2 = read_f32(platform::rel(0x80C6_AAE0usize));
    write_f32(this + 4, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_AAE4usize));
    write_f32(this + 8, global_3);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B590` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c4b590() -> u32 {
    let global = read_u16(platform::rel(0x80C6_AAE8usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C4B5A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c4b5a0() -> u32 {
    let global = read_u16(platform::rel(0x80C6_AAF4usize)) as i16 as u32;
    global
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B650` (`d_en_bossNP`), 176 bytes.
pub unsafe fn step_through_800aa7f0_80c4b650(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800A_A7F0, this as u32);
    let chosen: u32;
    let chosen_2: u32;
    if result != 0 {
        let object_af0 = read_u32(this + 0xAF0) as usize;
        let field_3c = read_u32(object_af0 + 0x3C);
        chosen = object_af0 as u32;
        chosen_2 = field_3c;
    } else {
        let object_af0_2 = read_u32(this + 0xAF0) as usize;
        let field_40 = read_u32(object_af0_2 + 0x40);
        chosen = object_af0_2 as u32;
        chosen_2 = field_40;
    }
    let chosen_3: u32;
    if chosen_2 != 0 {
        let global = read_u32(platform::rel(0x80C6_AB2Cusize));
        call4(0x800E_7880, stack as u32, (this + 0x604) as u32, global, 0x8037_7DC8);
        let local_c = read_f32(stack + 4);
        let field_b0 = read_f32(this + 0xB0);
        if local_c < field_b0 {
            write_f32(stack + 4, field_b0);
        }
        let global_2 = read_f32(platform::rel(0x80C5_8FA8usize));
        write_f32(stack + 8, global_2);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(chosen_2, 0, stack as u32, 0, 0, local_c);
        chosen_3 = result_3;
    } else {
        chosen_3 = chosen;
    }
    chosen_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B770` (`d_en_bossNP`), 116 bytes.
pub unsafe fn step_through_800a9f70_80c4b770(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_9F70, this as u32);
    call2(platform::rel(0x80C4_B870usize), this as u32, 0);
    let global = read_u32(platform::rel(0x80C6_AB2Cusize));
    let result_3 = call4(0x800E_7880, stack as u32, (this + 0x604) as u32, global, 0x8037_7DC8);
    let local_c = read_f32(stack + 4);
    let field_d4 = read_f32(this + 0xD4);
    let field_b0 = read_f32(this + 0xB0);
    if fsubs(f64::from(local_c), f64::from(field_d4)) > field_b0 {
        write_f32(this + 0xB0, fsubs(f64::from(local_c), f64::from(field_d4)));
    }
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B7F0` (`d_en_bossNP`), 120 bytes.
pub unsafe fn step_through_80168080_80c4b7f0(this: usize) {
    let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let result = method_call((this + 0x644) as u32);
    let global = read_f32(platform::rel(0x80C5_8F7Cusize));
    if result >= global {
        let global_2 = read_f32(platform::rel(0x80C5_8FACusize));
        if result <= global_2 {
            let object_544 = read_u32(this + 0x544) as usize;
            let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
            let method = read_u32(object_544 + 0x34) as usize;
            call4(method, (this + 0x544) as u32, 0x555, field_5f0, 0);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B8E0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c4b8e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_ABA4u32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4B960` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_800ab7c0_80c4b960(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80C7_0D0Cu32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_3, this as u32, 0x8035_8284);
        chosen = result_3;
    } else {
        let result_4 = call1(0x800A_B7C0, this as u32);
        chosen = result_4;
    }
    chosen
}

/// Calls `0x800ABB80`.
///
/// # Original (untabled)
/// - Address: `0x80C4BB50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb80_80c4bb50(arg3: u32) -> u32 {
    let result = call1(0x800A_BB80, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4BB60` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_800abb90_80c4bb60(this: usize) {
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method = read_u32(object_6ac + 0x14) as usize;
    call1(method, (this + 0x6AC) as u32);
    call1(0x800A_BB90, this as u32);
    let result_3 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    if result_3 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
    let result_4 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_4 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xE8, global_2);
    }
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C4BC80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c4bc80(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4BC90` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_800abf30_80c4bc90(this: usize) {
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method = read_u32(object_6ac + 0x14) as usize;
    call1(method, (this + 0x6AC) as u32);
    call1(0x800A_BF30, this as u32);
    let result_3 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    if result_3 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
    let result_4 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_4 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xE8, global_2);
    }
}

/// Calls `0x800AA370`.
///
/// # Original (untabled)
/// - Address: `0x80C4BD20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800aa370_80c4bd20(arg3: u32) -> u32 {
    let result = call1(0x800A_A370, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4BD30` (`d_en_bossNP`), 184 bytes.
pub unsafe fn step_through_8023a200_80c4bd30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_ABC0u32));
    write_u32(this + 0x6A8, result);
    write_u32(stack, result);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_2);
    call1(0x800A_C7A0, this as u32);
    let result_6 = call1(0x800A_B700, this as u32);
    let chosen: u32;
    if result_6 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method = read_u32(object_544 + 0x30) as usize;
        let result_7 = call4(method, (this + 0x544) as u32, 0x54D, field_5f0, 0);
        chosen = result_7;
    } else {
        chosen = result_6;
    }
    chosen
}

/// Calls `0x800AC840`.
///
/// # Original (untabled)
/// - Address: `0x80C4BDF0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_800ac840_80c4bdf0(this: usize) -> u32 {
    call1(0x800A_C840, this as u32);
    let global = read_f32(platform::rel(0x80C6_AB04usize));
    let global_2 = read_f32(platform::rel(0x80C6_AB00usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    platform::rel(0x80C6_AAA8u32)
}

/// Calls `0x800AD710`.
///
/// # Original (untabled)
/// - Address: `0x80C4C3F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad710_80c4c3f0(arg3: u32) -> u32 {
    let result = call1(0x800A_D710, arg3);
    result
}

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80C4C400` (`d_en_bossNP`), 164 bytes.
pub unsafe fn call_80096240_80c4c400(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u32(stack, 0x4330_0000);
    let field_7fbd3e60 = u32::from(read_u8(((result & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    let global = read_f32(platform::rel(0x80C5_8FE0usize));
    let field_120 = read_u32(this + 0x120);
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8FB0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8FB0usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u8(this + 0x348, result as u8);
    write_f32(this + 0x11C, global);
    let global_3 = read_f32(platform::rel(0x80C6_AB34usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0xF4, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    let global_4 = read_u32(platform::rel(0x80C6_AB38usize));
    write_u16(this + 0x500, global_4 as u16);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4C4B0` (`d_en_bossNP`), 460 bytes.
pub unsafe fn step_through_8006cd90_80c4c4b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        call1(0x800A_AF80, this as u32);
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_e8 = read_f32(this + 0xE8);
        let field_7fbd3e60 = u32::from(read_u8((((field_348.leading_zeros() >> 5) & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
        write_u32(stack, 0x4330_0000);
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8FB0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8FB0usize) + 4)));
        write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u8(this + 0x348, ((field_348.leading_zeros() >> 5) & 0xFF) as u8);
        write_f32(this + 0xE8, -field_e8);
        let global_3 = read_f32(platform::rel(0x80C6_AB34usize));
        write_f32(this + 0xF4, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x30) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x544) as u32, 0x511, field_5f0, 0, platform::rel(0x80C6_AAA8u32), fsubs(local_8, global_2), -field_e8);
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x570) as usize;
    call2(method_2, this as u32, field_102);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x544) as usize;
    call1(method_3, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x548) as usize;
    let result_10 = call1(method_4, this as u32);
    let field_500 = u32::from(read_u16(this + 0x500));
    let chosen: u32;
    if field_500 == 0 {
        let global_4 = u32::from(read_u8(platform::rel(0x80C6_AB4Cusize)));
        let chosen_2: u32;
        if global_4 != 0 {
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_4 + 0x520) as usize;
            let result_11 = call1(method_5, this as u32);
            let object_348 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60_2 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x102, ((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_11)) as u16);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0xD4) as usize;
            let result_12 = call3(method_6, this as u32, platform::rel(0x80C7_0D0Cu32), 0x8042_C1A0);
            chosen_2 = result_12;
        } else {
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_7 = read_u32(object_60_6 + 0xD4) as usize;
            let result_13 = call2(method_7, this as u32, platform::rel(0x80C7_10CCu32));
            chosen_2 = result_13;
        }
        chosen = chosen_2;
    } else {
        chosen = result_10;
    }
    chosen
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C4C680` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c4c680(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Stores 2 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x80C4C690` (`d_en_bossNP`), 24 bytes.
pub unsafe fn copy_into_104_80c4c690(this: usize) {
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0x11C, global);
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4C6B0` (`d_en_bossNP`), 664 bytes.
pub unsafe fn step_through_80c05cb0_80c4c6b0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C6_AB3Cusize));
    let method_call = platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(u32, u32, u32, f32) -> f32);
    let result = method_call((this + 0xE8) as u32, platform::rel(0x80C6_ABCCu32), platform::rel(0x80C6_AAA8u32), global);
    write_f32(this + 0xE8, result);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global_2);
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_e8 = read_f32(this + 0xE8);
        let field_7fbd3e60 = u32::from(read_u8((((field_348.leading_zeros() >> 5) & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
        write_u32(stack, 0x4330_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8FB0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8FB0usize) + 4)));
        write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u8(this + 0x348, ((field_348.leading_zeros() >> 5) & 0xFF) as u8);
        write_f32(this + 0xE8, -field_e8);
        let global_4 = read_f32(platform::rel(0x80C6_AB34usize));
        write_f32(this + 0xF4, (f64::from(fsubs(local_8, global_3)) * f64::from(global_4)) as f32);
    }
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u32(stack + 4, field_ac0 ^ 0x8000_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_8FB0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_8FB0usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_6 = read_f32(platform::rel(0x80C6_AB40usize));
    let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, fctiwz(fadds(f64::from(fsubs(local_8_2, global_5)), f64::from(global_6))));
    let local_14 = read_u32(stack + 0xC);
    write_u16(this + 0xAC0, local_14 as u16);
    let global_7 = read_f32(platform::rel(0x80C6_AB44usize));
    write_u32(stack + 0x14, fctiwz(global_7));
    let local_1c = read_u32(stack + 0x14);
    if ((local_14 as i16 as u32) as i32) < ((local_1c as i16 as u32) as i32) {
        write_u16(this + 0xAC0, local_1c as u16);
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0_2) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x570) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_102, fsubs(local_8_2, global_5), global_5 as f32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x544) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x548) as usize;
    call1(method_3, this as u32);
    let field_e8_2 = read_f32(this + 0xE8);
    let global_8 = read_f32(platform::rel(0x80C6_AB48usize));
    let chosen: u32;
    if field_e8_2.abs() <= global_8 {
        let global_9 = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xE8, global_9);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
        let result_9 = method_call(this as u32, (this + 0xAC) as u32, field_e8_2.abs());
        write_u8(this + 0x348, result_9 as u8);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_4 + 0x520) as usize;
        let result_10 = call1(method_4, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_ac0_3 = read_u16(this + 0xAC0) as i16 as u32;
        let field_7fbd3e60_2 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let chosen_2: u32;
        if (field_102_2 as i32) < (0x7FFFu32.wrapping_sub(field_ac0_3) as i32) {
            if (field_102_2 as i32) > ((((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as i32) {
                return (field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10);
            }
            if ((((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as i32) > (field_ac0_3.wrapping_add(field_102_2) as i32) {
                return (field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10);
            }
            write_u16(this + 0x102, (((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as u16);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_5 + 0xD4) as usize;
            let result_11 = call4(method_5, this as u32, platform::rel(0x80C7_0D0Cu32), field_102_2, field_ac0_3);
            chosen_2 = result_11;
        } else {
            if (field_102_2 as i32) > ((((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as i32) {
                if ((((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as i32) < (0x8000u32 as i32) {
                    return 0x0001_0000;
                }
                if ((((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as i32) > (field_ac0_3.wrapping_add(field_102_2) as i32) {
                    return 0x0001_0000;
                }
            }
            write_u16(this + 0x102, (((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_10)) as i16 as u32) as u16);
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_6 + 0xD4) as usize;
            let result_12 = call4(method_6, this as u32, 0x8035_85C4, field_102_2, field_ac0_3);
            chosen_2 = result_12;
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80C6_AAA8u32);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4C950` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4c950() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4C960` (`d_en_bossNP`), 136 bytes.
pub unsafe fn step_through_8023a200_80c4c960(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_ABD0u32));
    write_u32(this + 0x6A8, result);
    write_u32(stack, result);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_2);
    let result_5 = call1(0x800A_DCE0, this as u32);
    result_5
}

/// Calls `0x800ADE40`.
///
/// # Original (untabled)
/// - Address: `0x80C4C9F0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn call_800ade40_80c4c9f0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_AB04usize));
    let global_2 = read_f32(platform::rel(0x80C6_AB00usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let method_call = platform::guest_fn!(0x800A_DE40, fn(u32, u32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x80C6_AAA8u32), global);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CA10` (`d_en_bossNP`), 196 bytes.
pub unsafe fn step_through_800ade50_80c4ca10(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method = read_u32(object_6ac + 0x14) as usize;
    call1(method, (this + 0x6AC) as u32);
    call1(0x800A_DE50, this as u32);
    let global = read_f32(platform::rel(0x80C5_8FE4usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_3 = method_call((this + 0x644) as u32, global);
    if result_3 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x560) as usize;
        call1(method_2, this as u32);
    }
    let field_794 = read_u32(this + 0x794);
    let chosen: u32;
    if field_794 & 1 != 0 {
        let chosen_2: u32;
        if field_794 & 2 == 0 {
            let global_2 = read_u32(platform::rel(0x80C6_AB2Cusize));
            let result_5 = call4(0x800E_7880, stack as u32, (this + 0x604) as u32, global_2, 0x8037_7DC8);
            let local_c = read_f32(stack + 4);
            let field_b0 = read_f32(this + 0xB0);
            let global_3 = read_f32(platform::rel(0x80C6_AB00usize));
            write_f32(this + 0x164, global_3);
            write_f32(this + 0x168, fsubs(f64::from(local_c), f64::from(field_b0)));
            chosen_2 = result_5;
        } else {
            chosen_2 = field_794;
        }
        chosen = chosen_2;
    } else {
        chosen = field_794;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CAE0` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8023a0b0_80c4cae0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_4 = read_u32(object_760 + 4);
    if field_4 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_4);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_8FE8usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, global_2);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x57C) as usize;
    let result_5 = call1(method, this as u32);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4CB70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4cb70() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CB80` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c4cb80(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x5DC) as usize;
    call1(method_2, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x57C) as usize;
    call1(method_3, this as u32);
    let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_6 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80C7_0E4Cu32));
        chosen = result_8;
    } else {
        chosen = result_7;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CC40` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c4cc40(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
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
/// - Address: `0x80C4CCC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4ccc0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CCD0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8006cde0_80c4ccd0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4CD40` (`d_en_bossNP`), 328 bytes.
pub unsafe fn step_through_8023a0b0_80c4cd40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_c = read_u32(object_760 + 0xC);
    if field_c != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_c);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, global_2);
    }
    call4(0x800E_78E0, (stack + 4) as u32, (this + 0x604) as u32, platform::rel(0x80C6_ABDCu32), 0x8037_7DC8);
    let object_e7c = read_u32(this + 0xE7C) as usize;
    let method = read_u32(object_e7c + 0xA0) as usize;
    call6(method, (this + 0xE7C) as u32, platform::rel(0x80C6_ABF0u32), 0, (stack + 4) as u32, 0, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x580) as usize;
    call1(method_2, this as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8FECusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_8 = method_call((this + 0x644) as u32, global_3);
    if result_8 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method_3 = read_u32(object_544 + 0x30) as usize;
        call4(method_3, (this + 0x544) as u32, 0x557, field_5f0, 0);
    }
    let global_4 = read_f32(platform::rel(0x80C5_8FACusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_10 = method_call((this + 0x644) as u32, global_4);
    let chosen: u32;
    if result_10 != 0 {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
        let method_4 = read_u32(object_544_2 + 0x30) as usize;
        let result_11 = call4(method_4, (this + 0x544) as u32, 0x556, field_5f0_2, 0);
        chosen = result_11;
    } else {
        chosen = result_10;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4CE90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4ce90() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D0C0` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c4d0c0(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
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
/// - Address: `0x80C4D140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4d140() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D150` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8006cde0_80c4d150(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4D300` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4d300() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D310` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80c4d310(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_8FF4usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C7_0F0Cu32), global);
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D3B0` (`d_en_bossNP`), 236 bytes.
pub unsafe fn step_through_8023a0b0_80c4d3b0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C6_AB54usize));
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_ABFCu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_ABFCu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8F78usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    let result_8 = method_call((this + 0x6AC) as u32, 0, global_4);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4D4A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4d4a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4D6D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4d6d0() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D6E0` (`d_en_bossNP`), 420 bytes.
pub unsafe fn step_through_8006cde0_80c4d6e0(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80C5_8FFCusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x644) as u32, global);
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
        let method_4 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method_5 = read_u32(object_544 + 0x30) as usize;
        call4(method_5, (this + 0x544) as u32, 0x559, field_5f0, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_8F80usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_3);
        if result_9 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_8F74usize));
            let method_6 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
            let method_7 = read_u32(object_544_2 + 0x30) as usize;
            call4(method_7, (this + 0x544) as u32, 0x55A, field_5f0_2, 0);
        }
    }
    let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_12 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_8F78usize));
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

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D890` (`d_en_bossNP`), 284 bytes.
pub unsafe fn step_through_8023a0b0_80c4d890(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_AC1Cu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8F78usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_AC1Cu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8F78usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8F74usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let field_120 = read_u32(this + 0x120);
    let global_5 = read_f32(platform::rel(0x80C5_8F78usize));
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
/// - Address: `0x80C4D9B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4d9b0() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4D9C0` (`d_en_bossNP`), 312 bytes.
pub unsafe fn step_through_8006cde0_80c4d9c0(this: usize) -> u32 {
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
        let global = read_f32(platform::rel(0x80C5_8F78usize));
        write_f32(this + 0xEC, global);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80C7_0FCCu32));
        chosen = result_8;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_9000usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_2);
        let chosen_2: u32;
        if result_9 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
            let method_5 = read_u32(object_544 + 0x30) as usize;
            let result_10 = call4(method_5, (this + 0x544) as u32, 0x55B, field_5f0, 0);
            chosen_2 = result_10;
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_9004usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_11 = method_call((this + 0x644) as u32, global_3);
            let chosen_3: u32;
            if result_11 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
                let method_6 = read_u32(object_544_2 + 0x30) as usize;
                let result_12 = call4(method_6, (this + 0x544) as u32, 0x55C, field_5f0_2, 0);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4DB00` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c4db00(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_754 = read_u32(this + 0x754) as usize;
    let field_0 = read_u32(object_754);
    if field_0 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_0);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_9008usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let field_acc = read_f32(this + 0xACC);
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, field_acc);
    }
    let global_2 = read_f32(platform::rel(0x80C5_8F78usize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u8(this + 0x348, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C4DBA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4dba0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4DBB0` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c4dbb0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8F78usize));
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
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C7_100Cu32));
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
/// - Address: `0x80C4DE70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c4de70() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C4DE80` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c4de80(this: usize, value1: f32) -> f32 {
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
        let global = read_f32(platform::rel(0x80C5_8F80usize));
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
/// - Address: `0x80C4EF40` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c4ef40(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C4F0C0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c4f1a0_80c4f0c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C4_F1A0usize), field_30);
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
/// - Address: `0x80C4F310` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c4f310(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80C4FB70` (`d_en_bossNP`), 204 bytes.
pub unsafe fn run_member_80c4fb70(this: usize) -> u32 {
    let field_2e0 = u32::from(read_u8(this + 0x2E0));
    if field_2e0 == 0 {
        let field_2e2 = u32::from(read_u8(this + 0x2E2));
        if field_2e2 == 0 {
            return this as u32;
        }
    }
    let result = call1(platform::rel(0x80C4_FC70usize), this as u32);
    let chosen: u32;
    if result == 0 {
        let global = read_u32(0x8031_5B98);
        if global == 1 {
            let field_2e3 = u32::from(read_u8(this + 0x2E3));
            if field_2e3 == 0 {
                let object_184 = read_u32(this + 0x184) as usize;
                let global_2 = read_f32(platform::rel(0x80C5_91F0usize));
                let object_28 = read_u32(object_184 + 0x28) as usize;
                let field_8 = read_f32(object_28 + 8);
                if field_8 >= global_2 {
                    let global_3 = read_u32(0x8042_A488);
                    let method_call = platform::guest_fn!(0x8019_5380, fn(u32, u32, u32, f32) -> u32);
                    method_call(global_3, 0x3AB, 1, field_8);
                    write_u8(this + 0x2E3, 1);
                }
            }
        }
        let field_2e4 = read_u32(this + 0x2E4);
        let (member, receiver) =
            ptmf_scall_target(this, Descriptor::new(field_2e4.wrapping_mul(0xC).wrapping_add(platform::rel(0x80C5_9190u32)) as usize));
        let result_3 = call2(member, receiver as u32, platform::rel(0x80C5_9190u32));
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80C4FC40` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_80006ea0_80c4fc40(this: usize) -> u32 {
    let field_2e0 = u32::from(read_u8(this + 0x2E0));
    if field_2e0 == 0 {
        return this as u32;
    }
    let field_2e2 = u32::from(read_u8(this + 0x2E2));
    if field_2e2 == 0 {
        return this as u32;
    }
    let result = call1(0x8000_6EA0, this as u32);
    result
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80C4FC60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800c9930_80c4fc60(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3);
    result
}

/// Calls `0x800C9610`.
///
/// # Original (untabled)
/// - Address: `0x80C50420` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_800c9610_80c50420(this: usize) -> u32 {
    let result = call2(0x800C_9610, this as u32, 0);
    if result == 0 {
        write_u32(this + 0x2E4, 2);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C50700` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800c9610_80c50700(this: usize) -> u32 {
    let result = call2(0x800C_9610, this as u32, 0xFFFF_FFFF);
    let chosen: u32;
    if result == 0 {
        let result_2 = call1(platform::rel(0x80C4_FDE0usize), this as u32);
        write_u32(this + 0x2E4, 7);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C50750` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800c9610_80c50750(this: usize) -> u32 {
    let result = call2(0x800C_9610, this as u32, 1);
    let chosen: u32;
    if result == 0 {
        let result_2 = call1(platform::rel(0x80C4_FDE0usize), this as u32);
        write_u32(this + 0x2E4, 7);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C507A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c507a0() {
}

/// Calls `0x80C00160`.
///
/// # Original (untabled)
/// - Address: `0x80C507B0` (`d_en_bossNP`), 132 bytes.
pub unsafe fn call_80c00160_80c507b0() {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_9284usize));
    let global_2 = read_f32(platform::rel(0x80C5_9288usize));
    let global_3 = read_f32(platform::rel(0x80C5_928Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x80C6_B934usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x80C6_B940usize), global);
    write_f32(platform::rel(0x80C6_B944usize), global_2);
    write_f32(platform::rel(0x80C6_B948usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80C5_0840u32), platform::rel(0x80C7_1108u32), platform::rel(0x80C6_B928u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x80C7_1114usize), global_5);
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80C50840` (`d_en_bossNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80c50840() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80C6_B928u32), platform::rel(0x80C5_0860u32), 0x24, 1);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C50860` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c50860(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls `0x80C51450`.
///
/// # Original (untabled)
/// - Address: `0x80C50AA0` (`d_en_bossNP`), 112 bytes.
pub unsafe fn call_80c51450_80c50aa0(this: usize, arg4: u32) {
    let global = read_f32(platform::rel(0x80C5_92A0usize));
    write_u32(this, platform::rel(0x80C6_C474u32));
    write_u32(this + 8, arg4);
    write_f32(this + 0x1C, global);
    write_f32(this + 0x20, global);
    write_u8(this + 0x50, 0);
    write_u32(this + 0x5C, 0xFFFF_FFFF);
    write_u32(this + 0xC, 0);
    write_u32(this + 0x14, 0);
    write_u32(this + 0x10, 0);
    write_u32(this + 0x18, 0);
    call4(platform::rel(0x80C5_1450usize), this as u32, arg4, 0, platform::rel(0x80C6_C474u32));
}

/// Calls `0x80C512F0`.
///
/// # Original (untabled)
/// - Address: `0x80C50BE0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn call_80c512f0_80c50be0(this: usize) {
    call2(platform::rel(0x80C5_12F0usize), this as u32, 0);
    let global = read_f32(platform::rel(0x80C5_92A0usize));
    write_u32(this + 0x24, 0xD);
    write_u16(this + 0x2C, 0xFFFF);
    write_f32(this + 0x30, global);
}

/// Calls the virtual method in slot `+0x80C6C430`.
///
/// # Original (untabled)
/// - Address: `0x80C50C30` (`d_en_bossNP`), 1284 bytes.
pub unsafe fn call_slot_80c6c430_80c50c30(this: usize) -> u32 {
    // A `switch` on the step word at `+0x24` (jump table `0x80C6C430`); only
    // the last step reports completion.
    let owner = this as u32;
    let demo = read_u32(0x8042_A284) as usize;
    let body = || read_u32(this + 0x8) as usize;
    let param = |offset: u32| platform::rel(0x80C6_C194 + offset) as usize;
    let param_f32 = |offset: u32| read_f32(param(offset));
    let param_s16 = |offset: u32| read_u16(param(offset)) as i16 as i32 as u32;
    let goto = |step: u32| write_u32(this + 0x24, step);
    let timer_done = |frames: u32| {
        call2(platform::rel(0x80C5_17B0u32) as usize, owner, frames) != 0
    };
    let find_target = || call2(0x8016_2D50, 644, 0) as usize;
    // Points the demo camera record at the position kept at `+0x38`.
    let watch = |mode: u32, target: u32| {
        write_u32(demo + 0x604, mode);
        write_u32(demo + 0x5F4, target);
        write_u32(demo + 0x5F0, 0);
        write_u8(demo + 0x624, 0);
        write_u32(demo + 0x608, 0);
    };
    let take_target_position = || {
        let target = find_target();
        for axis in 0..3 {
            let value = read_f32(target + 0xAC + axis * 4);
            write_f32(this + 0x38 + axis * 4, value);
        }
    };
    let jump = |position: u32, frames: u32, extra: u32, speed: f32, x: f32, y: f32| {
        platform::guest_fn!(0x800F_69F0u32, fn(u32, u32, u32, u32, u32, f32, f32, f32))(
            body() as u32,
            position,
            0,
            frames,
            extra,
            speed,
            x,
            y,
        );
    };
    match read_u32(this + 0x24) {
        1 => {
            let position = platform::GuestLocal::at_frame(0x38, [0.0f32; 3]);
            call3(platform::rel(0x80C5_1430u32) as usize, position.as_ptr() as u32, owner, 0);
            let scale = read_f32(body() + 0x658);
            jump(
                position.as_ptr() as u32,
                param_s16(0x234),
                0x8037_7DE0,
                param_f32(0x230),
                param_f32(0x238) * scale,
                param_f32(0x23C) * scale,
            );
            goto(2);
        }
        2 => {
            if call1(0x800F_6AB0, body() as u32) != 0 {
                goto(13);
            }
        }
        5 => {
            if !timer_done(param_s16(0x20C)) {
                return 0;
            }
            let height = param_f32(0x0) + param_f32(0x4);
            let point = platform::GuestLocal::at_frame(0x44, [0.0f32; 3]);
            platform::guest_fn!(0x8010_6B40u32, fn(u32, u32, f32))(
                point.as_ptr() as u32,
                read_u32(this + 0xC),
                height,
            );
            let object = body();
            let delta_x = read_f32(point.as_ptr() as usize) - read_f32(object + 0xAC);
            let delta_z = read_f32(point.as_ptr() as usize + 8) - read_f32(object + 0xB4);
            let angle = platform::guest_fn!(0x8016_11C0u32, fn(f32, f32) -> u32)(delta_x, delta_z);
            let turn = i32::from(angle as u16 as i16) - i32::from(read_u16(body() + 0x102) as i16);
            let frames = i32::from(read_u16(param(0x20E)) as i16);
            goto(6);
            write_u16(this + 0x34, turn.checked_div(frames).unwrap_or(0) as u16);
        }
        6 => {
            if timer_done(param_s16(0x20E)) {
                goto(7);
            }
            let step = read_u16(this + 0x34) as i16 as i32 as u32;
            call3(0x800F_64C0, body() as u32, step, 1);
        }
        7 => {
            if timer_done(param_s16(0x214)) {
                goto(8);
            }
        }
        8 => {
            let half = i32::from(read_u16(param(0x20E)) as i16) / 2;
            if timer_done(half as u32) {
                goto(9);
                take_target_position();
                watch(2, (this + 0x38) as u32);
                call2(platform::rel(0x8078_B120u32) as usize, body() as u32, 1);
            }
        }
        9 => {
            if call2(platform::rel(0x80C5_1310u32) as usize, owner, 0) != 0 {
                goto(10);
                call2(platform::rel(0x8078_B120u32) as usize, body() as u32, 1);
            }
            let target = find_target();
            let object = body();
            for axis in 0..3 {
                let delta = read_f32(target + 0xAC + axis * 4) - read_f32(object + 0xAC + axis * 4);
                write_f32(this + 0x44 + axis * 4, delta);
            }
            call2(0x800F_6410, object as u32, (this + 0x44) as u32);
        }
        10 => {
            let target = find_target();
            let position = platform::GuestLocal::at_frame(
                0x08,
                [
                    read_f32(target + 0xAC),
                    read_f32(target + 0xB0),
                    read_f32(target + 0xB4),
                ],
            );
            let scale = read_f32(body() + 0x658);
            jump(
                position.as_ptr() as u32,
                param_s16(0x220),
                (this + 0x44) as u32,
                param_f32(0x21C),
                param_f32(0x224) * scale,
                param_f32(0x228) * scale,
            );
            goto(11);
        }
        11 => {
            if call1(0x800F_6AB0, body() as u32) != 0 {
                goto(12);
                write_u8(body() + 0x124, 0);
                watch(7, (this + 0x38) as u32);
            }
        }
        12 => {
            if read_u32(demo + 0x5F4) == 0 {
                goto(16);
            }
        }
        13 => {
            let table = |offset: u32| read_f32(platform::rel(0x80C5_92A0 + offset) as usize);
            platform::guest_fn!(platform::rel(0x8078_B1D0u32), fn(u32, u32, f32, f32, f32))(
                body() as u32,
                0,
                table(0x4),
                table(0x8),
                table(0x0),
            );
            goto(15);
            let object = body() as u32;
            let made = call7(
                0x8010_5410,
                read_u32(0x8042_A27C),
                75,
                0,
                object + 0x1A4,
                platform::rel(0x80C6_C420u32) as u32,
                1,
                1,
            );
            write_u32(this + 0x5C, made);
        }
        14 => {
            let landed = call2(platform::rel(0x8078_B330u32) as usize, body() as u32, 0);
            if landed != 0 && read_u32(demo + 0x5F4) == 0 && timer_done(70) {
                goto(12);
                watch(7, (this + 0x38) as u32);
            }
            let object = body();
            if read_u8(object + 0x124) != 0
                && call2(platform::rel(0x8078_B330u32) as usize, object as u32, 0) != 0
            {
                call1(platform::rel(0x80C5_17F0u32) as usize, owner);
                call1(platform::rel(0x8077_0AA0u32) as usize, 0);
                write_u8(body() + 0x124, 0);
            }
        }
        15 => {
            if timer_done(param_s16(0x212)) {
                take_target_position();
                watch(2, (this + 0x38) as u32);
                goto(14);
            }
        }
        16 => return 1,
        _ => {}
    }
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C51140` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8078b1d0_80c51140(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_92A4usize));
    let global_2 = read_f32(platform::rel(0x80C5_92A8usize));
    let field_8 = read_u32(this + 8);
    let global_3 = read_f32(platform::rel(0x80C5_92A0usize));
    let method_call = platform::guest_fn!(platform::rel(0x8078_B1D0usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(field_8, 1, platform::rel(0x80C5_92A0u32), global, global_2, global_3);
    let field_8_2 = read_u32(this + 8);
    let global_4 = read_u32(0x8042_A27C);
    let result_2 = call7(0x8010_5410, global_4, 0x4C, 0, field_8_2.wrapping_add(0x1A4), platform::rel(0x80C6_C420u32), 1, 1);
    write_u32(this + 0x5C, result_2);
    write_u16(this + 0x2C, 0xFFFF);
    result_2
}

/// Calls `0x80C517B0`.
///
/// # Original (untabled)
/// - Address: `0x80C511C0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_80c517b0_80c511c0(arg3: u32) -> u32 {
    let global = read_u16(platform::rel(0x80C6_C410usize)) as i16 as u32;
    let result = call2(platform::rel(0x80C5_17B0usize), arg3, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C511D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c511d0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C511E0` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_80c517b0_80c511e0(this: usize) -> u32 {
    let global = read_u16(platform::rel(0x80C6_C412usize)) as i16 as u32;
    let result = call2(platform::rel(0x80C5_17B0usize), this as u32, global);
    let chosen: u32;
    if result != 0 {
        let field_8 = read_u32(this + 8);
        let global_2 = read_f32(platform::rel(0x80C5_92A4usize));
        let global_3 = read_f32(platform::rel(0x80C5_92A8usize));
        let global_4 = read_f32(platform::rel(0x80C5_92A0usize));
        let method_call = platform::guest_fn!(platform::rel(0x8078_B1D0usize), fn(u32, u32, f32, f32, f32) -> u32);
        method_call(field_8, 2, global_2, global_3, global_4);
        let field_8_2 = read_u32(this + 8);
        let global_5 = read_u32(0x8042_A27C);
        let result_3 = call7(0x8010_5410, global_5, 0x4D, 0, field_8_2.wrapping_add(0x1A4), platform::rel(0x80C6_C420u32), 1, 1);
        write_u32(this + 0x5C, result_3);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C51290` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c51290() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C512A0` (`d_en_bossNP`), 80 bytes.
pub unsafe fn step_through_8078b330_80c512a0(this: usize) -> u32 {
    let field_8 = read_u32(this + 8);
    let result = call2(platform::rel(0x8078_B330usize), field_8, 2);
    let chosen: u32;
    if result != 0 {
        call1(platform::rel(0x80C5_17F0usize), this as u32);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Calls `0x80C00160`.
///
/// # Original (untabled)
/// - Address: `0x80C51840` (`d_en_bossNP`), 1140 bytes.
pub unsafe fn call_80c00160_80c51840() -> u32 {
    // The original's frame of 0x200 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 126]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x80C5_92ACusize));
    let global_3 = read_f32(platform::rel(0x80C5_92B0usize));
    let global_4 = read_f32(platform::rel(0x80C5_92B4usize));
    write_u32(platform::rel(0x80C6_C17Cusize), global);
    write_f32(stack + 0x1E0, global_2);
    write_f32(stack + 0x1E4, global_3);
    write_f32(stack + 0x1E8, global_4);
    write_f32(platform::rel(0x80C6_C188usize), global_2);
    write_f32(platform::rel(0x80C6_C18Cusize), global_3);
    write_f32(platform::rel(0x80C6_C190usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80C5_1CC0u32), platform::rel(0x80C7_1118u32), platform::rel(0x80C6_C170u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x80C7_1131usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x80C7_1124usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x80C5_92A0usize));
        write_f32(stack + 0x1D4, global_7);
        write_f32(stack + 0x1D8, global_7);
        write_f32(stack + 0x1DC, global_7);
        write_f32(platform::rel(0x80C6_C1B0usize), global_7);
        write_f32(platform::rel(0x80C6_C1B4usize), global_7);
        write_f32(platform::rel(0x80C6_C1B8usize), global_7);
        write_f32(stack + 0x1C8, global_7);
        write_f32(stack + 0x1CC, global_7);
        write_f32(stack + 0x1D0, global_7);
        write_f32(platform::rel(0x80C6_C1BCusize), global_7);
        write_f32(platform::rel(0x80C6_C1C0usize), global_7);
        write_f32(platform::rel(0x80C6_C1C4usize), global_7);
        write_f32(stack + 0x1BC, global_7);
        write_f32(stack + 0x1C0, global_7);
        write_f32(stack + 0x1C4, global_7);
        write_f32(platform::rel(0x80C6_C1C8usize), global_7);
        write_f32(platform::rel(0x80C6_C1CCusize), global_7);
        write_f32(platform::rel(0x80C6_C1D0usize), global_7);
        write_f32(stack + 0x1B0, global_7);
        write_f32(stack + 0x1B4, global_7);
        write_f32(stack + 0x1B8, global_7);
        write_f32(platform::rel(0x80C6_C1D4usize), global_7);
        write_f32(platform::rel(0x80C6_C1D8usize), global_7);
        write_f32(platform::rel(0x80C6_C1DCusize), global_7);
        write_f32(stack + 0x1A4, global_7);
        write_f32(stack + 0x1A8, global_7);
        write_f32(stack + 0x1AC, global_7);
        write_f32(platform::rel(0x80C6_C1E0usize), global_7);
        write_f32(platform::rel(0x80C6_C1E4usize), global_7);
        write_f32(platform::rel(0x80C6_C1E8usize), global_7);
        write_f32(stack + 0x198, global_7);
        write_f32(stack + 0x19C, global_7);
        write_f32(stack + 0x1A0, global_7);
        write_f32(platform::rel(0x80C6_C1ECusize), global_7);
        write_f32(platform::rel(0x80C6_C1F0usize), global_7);
        write_f32(platform::rel(0x80C6_C1F4usize), global_7);
        write_f32(stack + 0x18C, global_7);
        write_f32(stack + 0x190, global_7);
        write_f32(stack + 0x194, global_7);
        write_f32(platform::rel(0x80C6_C1F8usize), global_7);
        write_f32(platform::rel(0x80C6_C1FCusize), global_7);
        write_f32(platform::rel(0x80C6_C200usize), global_7);
        write_f32(stack + 0x180, global_7);
        write_f32(stack + 0x184, global_7);
        write_f32(stack + 0x188, global_7);
        write_f32(platform::rel(0x80C6_C204usize), global_7);
        write_f32(platform::rel(0x80C6_C208usize), global_7);
        write_f32(platform::rel(0x80C6_C20Cusize), global_7);
        write_f32(stack + 0x174, global_7);
        write_f32(stack + 0x178, global_7);
        write_f32(stack + 0x17C, global_7);
        write_f32(platform::rel(0x80C6_C210usize), global_7);
        write_f32(platform::rel(0x80C6_C214usize), global_7);
        write_f32(platform::rel(0x80C6_C218usize), global_7);
        write_f32(stack + 0x168, global_7);
        write_f32(stack + 0x16C, global_7);
        write_f32(stack + 0x170, global_7);
        write_f32(platform::rel(0x80C6_C21Cusize), global_7);
        write_f32(platform::rel(0x80C6_C220usize), global_7);
        write_f32(platform::rel(0x80C6_C224usize), global_7);
        write_f32(stack + 0x15C, global_7);
        write_f32(stack + 0x160, global_7);
        write_f32(stack + 0x164, global_7);
        write_f32(platform::rel(0x80C6_C228usize), global_7);
        write_f32(platform::rel(0x80C6_C22Cusize), global_7);
        write_f32(platform::rel(0x80C6_C230usize), global_7);
        write_f32(stack + 0x150, global_7);
        write_f32(stack + 0x154, global_7);
        write_f32(stack + 0x158, global_7);
        write_f32(platform::rel(0x80C6_C234usize), global_7);
        write_f32(platform::rel(0x80C6_C238usize), global_7);
        write_f32(platform::rel(0x80C6_C23Cusize), global_7);
        write_f32(stack + 0x144, global_7);
        write_f32(stack + 0x148, global_7);
        write_f32(stack + 0x14C, global_7);
        write_f32(platform::rel(0x80C6_C240usize), global_7);
        write_f32(platform::rel(0x80C6_C244usize), global_7);
        write_f32(platform::rel(0x80C6_C248usize), global_7);
        write_f32(stack + 0x138, global_7);
        write_f32(stack + 0x13C, global_7);
        write_f32(stack + 0x140, global_7);
        write_f32(platform::rel(0x80C6_C24Cusize), global_7);
        write_f32(platform::rel(0x80C6_C250usize), global_7);
        write_f32(platform::rel(0x80C6_C254usize), global_7);
        write_f32(stack + 0x12C, global_7);
        write_f32(stack + 0x130, global_7);
        write_f32(stack + 0x134, global_7);
        write_f32(platform::rel(0x80C6_C258usize), global_7);
        write_f32(platform::rel(0x80C6_C25Cusize), global_7);
        write_f32(platform::rel(0x80C6_C260usize), global_7);
        write_f32(stack + 0x120, global_7);
        write_f32(stack + 0x124, global_7);
        write_f32(stack + 0x128, global_7);
        write_f32(platform::rel(0x80C6_C264usize), global_7);
        write_f32(platform::rel(0x80C6_C268usize), global_7);
        write_f32(platform::rel(0x80C6_C26Cusize), global_7);
        write_f32(stack + 0x114, global_7);
        write_f32(stack + 0x118, global_7);
        write_f32(stack + 0x11C, global_7);
        write_f32(platform::rel(0x80C6_C270usize), global_7);
        write_f32(platform::rel(0x80C6_C274usize), global_7);
        write_f32(platform::rel(0x80C6_C278usize), global_7);
        write_f32(stack + 0x108, global_7);
        write_f32(stack + 0x10C, global_7);
        write_f32(stack + 0x110, global_7);
        write_f32(platform::rel(0x80C6_C27Cusize), global_7);
        write_f32(platform::rel(0x80C6_C280usize), global_7);
        write_f32(platform::rel(0x80C6_C284usize), global_7);
        write_f32(stack + 0xFC, global_7);
        write_f32(stack + 0x100, global_7);
        write_f32(stack + 0x104, global_7);
        write_f32(platform::rel(0x80C6_C288usize), global_7);
        write_f32(platform::rel(0x80C6_C28Cusize), global_7);
        write_f32(platform::rel(0x80C6_C290usize), global_7);
        write_f32(stack + 0xF0, global_7);
        write_f32(stack + 0xF4, global_7);
        write_f32(stack + 0xF8, global_7);
        write_f32(platform::rel(0x80C6_C294usize), global_7);
        write_f32(platform::rel(0x80C6_C298usize), global_7);
        write_f32(platform::rel(0x80C6_C29Cusize), global_7);
        write_f32(stack + 0xE4, global_7);
        write_f32(stack + 0xE8, global_7);
        write_f32(stack + 0xEC, global_7);
        write_f32(platform::rel(0x80C6_C2A0usize), global_7);
        write_f32(platform::rel(0x80C6_C2A4usize), global_7);
        write_f32(platform::rel(0x80C6_C2A8usize), global_7);
        write_f32(stack + 0xD8, global_7);
        write_f32(stack + 0xDC, global_7);
        write_f32(stack + 0xE0, global_7);
        write_f32(platform::rel(0x80C6_C2ACusize), global_7);
        write_f32(platform::rel(0x80C6_C2B0usize), global_7);
        write_f32(platform::rel(0x80C6_C2B4usize), global_7);
        write_f32(stack + 0xCC, global_7);
        write_f32(stack + 0xD0, global_7);
        write_f32(stack + 0xD4, global_7);
        write_f32(platform::rel(0x80C6_C2B8usize), global_7);
        write_f32(platform::rel(0x80C6_C2BCusize), global_7);
        write_f32(platform::rel(0x80C6_C2C0usize), global_7);
        write_f32(stack + 0xC0, global_7);
        write_f32(stack + 0xC4, global_7);
        write_f32(stack + 0xC8, global_7);
        write_f32(platform::rel(0x80C6_C2C4usize), global_7);
        write_f32(platform::rel(0x80C6_C2C8usize), global_7);
        write_f32(platform::rel(0x80C6_C2CCusize), global_7);
        write_f32(stack + 0xB4, global_7);
        write_f32(stack + 0xB8, global_7);
        write_f32(stack + 0xBC, global_7);
        write_f32(platform::rel(0x80C6_C2D0usize), global_7);
        write_f32(platform::rel(0x80C6_C2D4usize), global_7);
        write_f32(platform::rel(0x80C6_C2D8usize), global_7);
        write_f32(stack + 0xA8, global_7);
        write_f32(stack + 0xAC, global_7);
        write_f32(stack + 0xB0, global_7);
        write_f32(platform::rel(0x80C6_C2DCusize), global_7);
        write_f32(platform::rel(0x80C6_C2E0usize), global_7);
        write_f32(platform::rel(0x80C6_C2E4usize), global_7);
        write_f32(stack + 0x9C, global_7);
        write_f32(stack + 0xA0, global_7);
        write_f32(stack + 0xA4, global_7);
        write_f32(platform::rel(0x80C6_C2E8usize), global_7);
        write_f32(platform::rel(0x80C6_C2ECusize), global_7);
        write_f32(platform::rel(0x80C6_C2F0usize), global_7);
        write_f32(stack + 0x90, global_7);
        write_f32(stack + 0x94, global_7);
        write_f32(stack + 0x98, global_7);
        write_f32(platform::rel(0x80C6_C2F4usize), global_7);
        write_f32(platform::rel(0x80C6_C2F8usize), global_7);
        write_f32(platform::rel(0x80C6_C2FCusize), global_7);
        write_f32(stack + 0x84, global_7);
        write_f32(stack + 0x88, global_7);
        write_f32(stack + 0x8C, global_7);
        write_f32(platform::rel(0x80C6_C300usize), global_7);
        write_f32(platform::rel(0x80C6_C304usize), global_7);
        write_f32(platform::rel(0x80C6_C308usize), global_7);
        write_f32(stack + 0x78, global_7);
        write_f32(stack + 0x7C, global_7);
        write_f32(stack + 0x80, global_7);
        write_f32(platform::rel(0x80C6_C30Cusize), global_7);
        write_f32(platform::rel(0x80C6_C310usize), global_7);
        write_f32(platform::rel(0x80C6_C314usize), global_7);
        write_f32(stack + 0x6C, global_7);
        write_f32(stack + 0x70, global_7);
        write_f32(stack + 0x74, global_7);
        write_f32(platform::rel(0x80C6_C318usize), global_7);
        write_f32(platform::rel(0x80C6_C31Cusize), global_7);
        write_f32(platform::rel(0x80C6_C320usize), global_7);
        write_f32(stack + 0x60, global_7);
        write_f32(stack + 0x64, global_7);
        write_f32(stack + 0x68, global_7);
        write_f32(platform::rel(0x80C6_C324usize), global_7);
        write_f32(platform::rel(0x80C6_C328usize), global_7);
        write_f32(platform::rel(0x80C6_C32Cusize), global_7);
        write_f32(stack + 0x54, global_7);
        write_f32(stack + 0x58, global_7);
        write_f32(stack + 0x5C, global_7);
        write_f32(platform::rel(0x80C6_C330usize), global_7);
        write_f32(platform::rel(0x80C6_C334usize), global_7);
        write_f32(platform::rel(0x80C6_C338usize), global_7);
        write_f32(stack + 0x48, global_7);
        write_f32(stack + 0x4C, global_7);
        write_f32(stack + 0x50, global_7);
        write_f32(platform::rel(0x80C6_C33Cusize), global_7);
        write_f32(platform::rel(0x80C6_C340usize), global_7);
        write_f32(platform::rel(0x80C6_C344usize), global_7);
        write_f32(stack + 0x3C, global_7);
        write_f32(stack + 0x40, global_7);
        write_f32(stack + 0x44, global_7);
        write_f32(platform::rel(0x80C6_C348usize), global_7);
        write_f32(platform::rel(0x80C6_C34Cusize), global_7);
        write_f32(platform::rel(0x80C6_C350usize), global_7);
        write_f32(stack + 0x30, global_7);
        write_f32(stack + 0x34, global_7);
        write_f32(stack + 0x38, global_7);
        write_f32(platform::rel(0x80C6_C354usize), global_7);
        write_f32(platform::rel(0x80C6_C358usize), global_7);
        write_f32(platform::rel(0x80C6_C35Cusize), global_7);
        write_f32(stack + 0x24, global_7);
        write_f32(stack + 0x28, global_7);
        write_f32(stack + 0x2C, global_7);
        write_f32(platform::rel(0x80C6_C360usize), global_7);
        write_f32(platform::rel(0x80C6_C364usize), global_7);
        write_f32(platform::rel(0x80C6_C368usize), global_7);
        write_f32(stack + 0x18, global_7);
        write_f32(stack + 0x1C, global_7);
        write_f32(stack + 0x20, global_7);
        write_f32(platform::rel(0x80C6_C36Cusize), global_7);
        write_f32(platform::rel(0x80C6_C370usize), global_7);
        write_f32(platform::rel(0x80C6_C374usize), global_7);
        write_f32(stack + 0xC, global_7);
        write_f32(stack + 0x10, global_7);
        write_f32(stack + 0x14, global_7);
        write_f32(platform::rel(0x80C6_C378usize), global_7);
        write_f32(platform::rel(0x80C6_C37Cusize), global_7);
        write_f32(platform::rel(0x80C6_C380usize), global_7);
        write_f32(stack, global_7);
        write_f32(stack + 4, global_7);
        write_f32(stack + 8, global_7);
        write_f32(platform::rel(0x80C6_C384usize), global_7);
        write_f32(platform::rel(0x80C6_C388usize), global_7);
        write_f32(platform::rel(0x80C6_C38Cusize), global_7);
        write_u8(platform::rel(0x80C7_1131usize), 1);
        chosen = platform::rel(0x80C6_C194u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80C51CC0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80c51cc0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80C6_C170u32), platform::rel(0x80C5_0860u32), 0x24, 1);
    result
}

/// Calls `0x80C55DB0`.
///
/// # Original (untabled)
/// - Address: `0x80C51CE0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_80c55db0_80c51ce0(this: usize) {
    call2(platform::rel(0x80C5_5DB0usize), this as u32, 0);
    write_u32(this + 4, platform::rel(0x80C6_C760u32));
}

/// Calls `0x800F1040`.
///
/// # Original (untabled)
/// - Address: `0x80C51D80` (`d_en_bossNP`), 160 bytes.
pub unsafe fn call_800f1040_80c51d80(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A18C) as usize;
    let pointer_2 = read_u32(0x8042_9F7C) as usize;
    let field_338c = read_u32(pointer + 0x338C);
    let result = call4(0x800F_1040, ((pointer as u32).wrapping_add(field_338c.wrapping_mul(0xBF8))).wrapping_add(0x1A0), (this + 0x3C) as u32, 0x8043_0000, pointer as u32);
    let field_60 = read_u32(pointer_2 + 0x60);
    let chosen: u32;
    if field_60 == 0 {
        let global = read_f32(platform::rel(0x80C7_1158usize));
        write_f32(this + 0x24, global);
        let global_2 = read_f32(platform::rel(0x80C7_115Cusize));
        write_f32(this + 0x28, global_2);
        let global_3 = read_f32(platform::rel(0x80C7_1160usize));
        write_f32(this + 0x2C, global_3);
        chosen = platform::rel(0x80C7_1158u32);
    } else {
        let field_3c = read_f32(this + 0x3C);
        let field_40 = read_f32(this + 0x40);
        let field_44 = read_f32(this + 0x44);
        write_f32(this + 0x24, field_3c);
        write_f32(this + 0x28, field_40);
        write_f32(this + 0x2C, field_44);
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C51E20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c51e20() {
}

/// Stores 3 fields, starting at `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80C51E30` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_c_80c51e30(this: usize) {
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_ac = read_f32(pointer + 0xAC);
    write_f32(this + 0xC, field_ac);
    let field_b0 = read_f32(pointer + 0xB0);
    write_f32(this + 0x10, field_b0);
    let field_b4 = read_f32(pointer + 0xB4);
    write_f32(this + 0x14, field_b4);
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C51E60` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c51e60() -> u32 {
    6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C51E70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c51e70() {
}

/// Calls `0x80C55DB0`.
///
/// # Original (untabled)
/// - Address: `0x80C51E80` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_80c55db0_80c51e80(this: usize) {
    call2(platform::rel(0x80C5_5DB0usize), this as u32, 1);
    write_u32(this + 4, platform::rel(0x80C6_C6D8u32));
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C52310` (`d_en_bossNP`), 412 bytes.
pub unsafe fn step_through_80c509b0_80c52310(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_2c = read_f32(this + 0x2C);
    let field_ac = read_f32(pointer + 0xAC);
    let field_54 = read_f32(this + 0x54);
    let field_28 = read_f32(this + 0x28);
    let field_24 = read_f32(this + 0x24);
    let field_b4 = read_f32(pointer + 0xB4);
    let field_b0 = read_f32(pointer + 0xB0);
    write_f32(stack + 0x3C, field_24);
    write_f32(stack + 4, field_28);
    write_f32(stack + 0x14, field_2c);
    write_f32(stack + 0x30, field_ac);
    write_f32(stack + 0x34, field_b0);
    write_f32(stack + 0x38, field_b4);
    let chosen: u32;
    if field_54 <= field_ac {
        let field_60 = read_f32(this + 0x60);
        let chosen_2: u32;
        if field_ac <= field_60 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    let chosen_3: f32;
    let chosen_4: f32;
    let chosen_5: f32;
    if chosen != 0 {
        let field_b8 = read_f32(pointer + 0xB8);
        let field_54_2 = read_f32(this + 0x54);
        let field_c0 = read_f32(pointer + 0xC0);
        let field_bc = read_f32(pointer + 0xBC);
        write_f32(stack + 0x24, field_b8);
        write_f32(stack + 0x28, field_bc);
        write_f32(stack + 0x2C, field_c0);
        let chosen_6: f32;
        let chosen_7: f32;
        if field_54_2 > field_b8 {
            let local_38 = read_f32(stack + 0x30);
            let field_24_2 = read_f32(this + 0x24);
            write_f32(this + 0x24, fadds(f64::from(field_24_2), f64::from(fsubs(f64::from(local_38), f64::from(field_54_2)))));
            chosen_6 = fsubs(f64::from(local_38), f64::from(field_54_2));
            chosen_7 = field_54_2;
        } else {
            let field_60_2 = read_f32(this + 0x60);
            let chosen_8: f32;
            if field_60_2 < field_b8 {
                let local_38_2 = read_f32(stack + 0x30);
                let field_24_3 = read_f32(this + 0x24);
                write_f32(this + 0x24, fadds(f64::from(field_24_3), f64::from(fsubs(f64::from(local_38_2), f64::from(field_60_2)))));
                chosen_8 = fsubs(f64::from(local_38_2), f64::from(field_60_2));
            } else {
                let local_38_3 = read_f32(stack + 0x30);
                let field_24_4 = read_f32(this + 0x24);
                write_f32(this + 0x24, fadds(f64::from(field_24_4), f64::from(fsubs(f64::from(local_38_3), f64::from(field_b8)))));
                chosen_8 = fsubs(f64::from(local_38_3), f64::from(field_b8));
            }
            chosen_6 = chosen_8;
            chosen_7 = field_60_2;
        }
        chosen_3 = chosen_6;
        chosen_4 = chosen_7;
        chosen_5 = field_b8;
    } else {
        chosen_3 = field_2c;
        chosen_4 = field_28;
        chosen_5 = field_24;
    }
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x80) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, pointer as u32, chosen_3, chosen_4, chosen_5, field_b4, field_ac);
    let object_4_2 = read_u32(this + 4) as usize;
    let method_2 = read_u32(object_4_2 + 0x54) as usize;
    call2(method_2, this as u32, result);
    call1(platform::rel(0x80C5_09B0usize), (this + 0x7C) as u32);
    let field_9c = read_f32(this + 0x9C);
    let field_98 = read_f32(this + 0x98);
    let field_94 = read_f32(this + 0x94);
    let field_24_5 = read_f32(this + 0x24);
    let field_28_2 = read_f32(this + 0x28);
    let field_2c_2 = read_f32(this + 0x2C);
    write_f32(stack + 0x18, field_94);
    let field_a4 = u32::from(read_u8(this + 0xA4));
    write_f32(stack + 0x1C, field_98);
    write_f32(stack + 0x20, field_9c);
    write_f32(this + 0x24, fadds(f64::from(field_24_5), f64::from(field_94)));
    write_f32(this + 0x28, fadds(f64::from(field_28_2), f64::from(field_98)));
    write_f32(this + 0x2C, fadds(f64::from(field_2c_2), f64::from(field_9c)));
    let method_call = platform::guest_fn!(platform::rel(0x80C5_6240usize), fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, 1, field_a4, fadds(f64::from(field_28_2), f64::from(field_98)), fadds(f64::from(field_24_5), f64::from(field_94)), field_94, field_98, field_9c);
    let field_24_6 = read_f32(this + 0x24);
    let field_28_3 = read_f32(this + 0x28);
    let field_2c_3 = read_f32(this + 0x2C);
    write_f32(this + 0xC, field_24_6);
    write_f32(this + 0x10, field_28_3);
    write_f32(this + 0x14, field_2c_3);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C524B0` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_virtual_80c524b0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(this + 4) as usize;
    let field_2c = read_f32(this + 0x2C);
    let method = read_u32(object_4 + 0x70) as usize;
    let field_28 = read_f32(this + 0x28);
    let field_24 = read_f32(this + 0x24);
    write_f32(stack + 0x30, field_24);
    write_f32(stack + 4, field_28);
    write_f32(stack + 0x14, field_2c);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x24) as u32, this as u32, (this + 0xC) as u32, field_28, field_24);
    let local_2c = read_f32(stack + 0x24);
    write_f32(this + 0xC, local_2c);
    let local_30 = read_f32(stack + 0x28);
    write_f32(this + 0x10, local_30);
    let local_34 = read_f32(stack + 0x2C);
    write_f32(this + 0x14, local_34);
    let object_4_2 = read_u32(this + 4) as usize;
    let method_2 = read_u32(object_4_2 + 0x70) as usize;
    let result_2 = call3(method_2, (stack + 0x18) as u32, this as u32, (this + 0x24) as u32);
    let local_20 = read_f32(stack + 0x18);
    write_f32(this + 0x24, local_20);
    let local_24 = read_f32(stack + 0x1C);
    write_f32(this + 0x28, local_24);
    let local_28 = read_f32(stack + 0x20);
    write_f32(this + 0x2C, local_28);
    result_2
}

/// Stores 5 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C52560` (`d_en_bossNP`), 64 bytes.
pub unsafe fn copy_into_0_80c52560(this: usize, arg4: usize, arg5: usize) -> f32 {
    let field_8 = read_f32(arg5 + 8);
    let field_4 = read_f32(arg5 + 4);
    let field_0 = read_f32(arg5);
    write_f32(this, field_0);
    write_f32(this + 4, field_4);
    write_f32(this + 8, field_8);
    let field_48 = read_f32(arg4 + 0x48);
    if field_0 > field_48 {
        write_f32(this, field_48);
    }
    let field_0_2 = read_f32(this);
    let field_3c = read_f32(arg4 + 0x3C);
    if !(field_0_2 < field_3c) {
        return field_0_2;
    }
    write_f32(this, field_3c);
    field_0_2
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80C52620` (`d_en_bossNP`), 80 bytes.
pub unsafe fn test_state_80c52620(this: usize, arg4: usize, arg5: usize) -> u32 {
    let field_0 = read_f32(arg5);
    let field_0_2 = read_f32(arg4);
    let chosen: u32;
    if field_0 > field_0_2 {
        chosen = 1;
    } else {
        let chosen_2: u32;
        if field_0 < field_0_2 {
            chosen_2 = 0;
        } else {
            chosen_2 = 6;
        }
        chosen = chosen_2;
    }
    let field_0_3 = read_f32(arg4);
    let field_54 = read_f32(this + 0x54);
    if !(field_0_3 < field_54) {
        let field_0_4 = read_f32(arg5);
        let field_60 = read_f32(this + 0x60);
        if !(field_0_4 > field_60) {
            return chosen;
        }
    }
    6
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C529B0` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_80c56240_80c529b0(this: usize, arg4: usize, value1: f32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_78 = read_u32(this + 0x78);
    if field_78 & 8 != 0 {
        call3(platform::rel(0x80C5_6240usize), this as u32, 8, 1);
    }
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x24) as usize;
    let result_2 = call3(method, this as u32, (this + 0x128) as u32, (this + 0x134) as u32);
    write_u8(this + 0x140, result_2 as u8);
    if result_2 & 0xFF != 0 {
        let field_0 = read_f32(arg4);
        let field_13c = read_f32(this + 0x13C);
        let field_14 = read_f32(this + 0x14);
        let field_138 = read_f32(this + 0x138);
        let field_10 = read_f32(this + 0x10);
        let field_4 = read_f32(arg4 + 4);
        let field_134 = read_f32(this + 0x134);
        let field_c = read_f32(this + 0xC);
        let field_8 = read_f32(arg4 + 8);
        write_f32(this + 0x118, value1.abs());
        write_f32(this + 0x11C, field_0);
        write_f32(this + 0x120, field_4);
        write_f32(this + 0x124, field_8);
        write_f32(stack, fsubs(f64::from(field_134), f64::from(field_c)));
        write_f32(stack + 4, fsubs(f64::from(field_138), f64::from(field_10)));
        write_f32(stack + 8, fsubs(f64::from(field_13c), f64::from(field_14)));
        write_f32(this + 0xB8, fsubs(f64::from(field_134), f64::from(field_c)));
        write_f32(this + 0xBC, fsubs(f64::from(field_138), f64::from(field_10)));
        write_f32(this + 0xC0, fsubs(f64::from(field_13c), f64::from(field_14)));
    }
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C52D20` (`d_en_bossNP`), 252 bytes.
pub unsafe fn step_through_801c14c0_80c52d20(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    let field_114 = read_f32(this + 0x114);
    let field_110 = read_f32(this + 0x110);
    let field_10c = read_f32(this + 0x10C);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD4, -field_110);
    write_f32(this + 0xD0, -field_10c);
    write_f32(this + 0xD8, -field_114);
    write_u8(this + 0xF8, 1);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x24, -field_10c);
    write_f32(stack + 0x28, -field_110);
    write_f32(stack + 0x2C, -field_114);
    write_f32(stack, fsubs(f64::from(-field_10c), f64::from(global)));
    write_f32(stack + 4, fsubs(f64::from(-field_110), f64::from(global)));
    write_f32(stack + 8, fsubs(f64::from(-field_114), f64::from(global)));
    let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, f32, f32, f32, f32, f32, f32, f32, f32) -> f32);
    let result = method_call(stack as u32, fsubs(f64::from(-field_10c), f64::from(global)), -field_10c, global, -field_114, -field_110, -field_10c, fsubs(f64::from(-field_110), f64::from(global)), fsubs(f64::from(-field_114), f64::from(global)));
    write_f32(this + 0xF4, result);
    let field_f8 = u32::from(read_u8(this + 0xF8));
    let result_2 = call3(platform::rel(0x80C5_6240usize), this as u32, 4, field_f8);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    write_f32(this + 0x10C, global_2);
    write_f32(this + 0x110, global_2);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xC4, global_2);
    write_f32(this + 0xC8, global_2);
    write_f32(this + 0xCC, global_2);
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global_2);
    write_f32(stack + 0x20, global_2);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_2);
    write_f32(stack + 0x14, global_2);
    result_2
}

/// Stores 8 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C52F00` (`d_en_bossNP`), 156 bytes.
pub unsafe fn copy_into_0_80c52f00(this: usize, arg4: usize, arg5: usize, _value1: f32, value2: f32) -> f32 {
    let field_3c = read_f32(this + 0x3C);
    let field_c = read_f32(this + 0xC);
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    write_f32(arg4, fsubs(f64::from(field_3c), f64::from(field_c)));
    let field_48 = read_f32(this + 0x48);
    let field_c_2 = read_f32(this + 0xC);
    let field_8 = read_f32(arg5 + 8);
    write_f32(arg5, fsubs(f64::from(field_48), f64::from(field_c_2)));
    let field_14 = read_f32(this + 0x14);
    write_f32(arg5 + 8, fsubs(f64::from(fadds(f64::from(field_8), f64::from(value2))), f64::from(field_14)));
    let field_8_2 = read_f32(arg4 + 8);
    let field_14_2 = read_f32(this + 0x14);
    let field_4 = read_f32(arg4 + 4);
    write_f32(arg4 + 8, fsubs(f64::from(fsubs(f64::from(field_8_2), f64::from(value2))), f64::from(field_14_2)));
    let field_10 = read_f32(this + 0x10);
    write_f32(arg4 + 4, fsubs(f64::from(field_4), f64::from(field_10)));
    let field_4_2 = read_f32(arg5 + 4);
    let field_10_2 = read_f32(this + 0x10);
    write_f32(arg5 + 4, fsubs(f64::from(field_4_2), f64::from(field_10_2)));
    let field_8_3 = read_f32(arg4 + 8);
    if field_8_3 < global {
        write_f32(arg4 + 8, global);
    }
    let field_8_4 = read_f32(arg5 + 8);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    if !(field_8_4 > global_2) {
        return field_8_4;
    }
    write_f32(arg5 + 8, global_2);
    field_8_4
}

/// Stores 2 fields, starting at `+0x8`.
///
/// # Original (untabled)
/// - Address: `0x80C52FA0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn copy_into_8_80c52fa0(_arg3: u32, arg4: usize, arg5: usize) -> f32 {
    let field_8 = read_f32(arg4 + 8);
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    let chosen: f32;
    if field_8 < global {
        chosen = global;
    } else {
        chosen = field_8;
    }
    write_f32(arg4 + 8, chosen);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    let field_8_2 = read_f32(arg5 + 8);
    let chosen_2: f32;
    if field_8_2 > global_2 {
        chosen_2 = global_2;
    } else {
        chosen_2 = field_8_2;
    }
    write_f32(arg5 + 8, chosen_2);
    chosen_2
}

/// Calls the virtual method in slot `+0x7C`.
///
/// # Original (untabled)
/// - Address: `0x80C52FF0` (`d_en_bossNP`), 80 bytes.
pub unsafe fn call_slot_7c_80c52ff0(arg3: u32, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_b4 = read_f32(pointer + 0xB4);
    let field_b0 = read_f32(pointer + 0xB0);
    let field_ac = read_f32(pointer + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let object_4 = read_u32(arg4 + 4) as usize;
    let method = read_u32(object_4 + 0x7C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(arg3, arg4 as u32, stack as u32, pointer as u32, field_b0, field_ac);
    result
}

/// Stores 6 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80C53040` (`d_en_bossNP`), 120 bytes.
pub unsafe fn copy_into_4_80c53040(this: usize, arg4: usize, arg5: usize) -> f32 {
    let field_0 = read_f32(arg5);
    let global = read_f32(platform::rel(0x80C7_1158usize));
    let global_2 = read_f32(platform::rel(0x80C7_1160usize));
    let global_3 = read_f32(platform::rel(0x80C7_115Cusize));
    write_f32(this + 4, global_3);
    write_f32(this, global);
    write_f32(this + 8, global_2);
    let field_3c = read_f32(arg4 + 0x3C);
    if field_3c <= field_0 {
        let field_48 = read_f32(arg4 + 0x48);
        if field_0 <= field_48 {
            write_f32(this, field_0);
            return field_0;
        }
    }
    let field_0_2 = read_f32(arg5);
    let field_3c_2 = read_f32(arg4 + 0x3C);
    if field_0_2 < field_3c_2 {
        write_f32(this, field_3c_2);
        return field_0_2;
    }
    let field_48_2 = read_f32(arg4 + 0x48);
    if !(field_0_2 > field_48_2) {
        return field_0_2;
    }
    write_f32(this, field_48_2);
    field_0_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C537B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c537b0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C53DD0` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_virtual_80c53dd0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(this + 4) as usize;
    let field_2c = read_f32(this + 0x2C);
    let method = read_u32(object_4 + 0x70) as usize;
    let field_28 = read_f32(this + 0x28);
    let field_24 = read_f32(this + 0x24);
    write_f32(stack + 0x30, field_24);
    write_f32(stack + 4, field_28);
    write_f32(stack + 0x14, field_2c);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x24) as u32, this as u32, (this + 0x24) as u32, field_28, field_24);
    let local_2c = read_f32(stack + 0x24);
    write_f32(this + 0x24, local_2c);
    let local_30 = read_f32(stack + 0x28);
    write_f32(this + 0x28, local_30);
    let local_34 = read_f32(stack + 0x2C);
    write_f32(this + 0x2C, local_34);
    let object_4_2 = read_u32(this + 4) as usize;
    let method_2 = read_u32(object_4_2 + 0x70) as usize;
    let result_2 = call3(method_2, (stack + 0x18) as u32, this as u32, (this + 0xC) as u32);
    let local_20 = read_f32(stack + 0x18);
    write_f32(this + 0xC, local_20);
    let local_24 = read_f32(stack + 0x1C);
    write_f32(this + 0x10, local_24);
    let local_28 = read_f32(stack + 0x20);
    write_f32(this + 0x14, local_28);
    result_2
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80C53F40` (`d_en_bossNP`), 80 bytes.
pub unsafe fn test_state_80c53f40(this: usize, arg4: usize, arg5: usize) -> u32 {
    let field_8 = read_f32(arg5 + 8);
    let field_8_2 = read_f32(arg4 + 8);
    let chosen: u32;
    if field_8 > field_8_2 {
        chosen = 4;
    } else {
        let chosen_2: u32;
        if field_8 < field_8_2 {
            chosen_2 = 5;
        } else {
            chosen_2 = 6;
        }
        chosen = chosen_2;
    }
    let field_8_3 = read_f32(arg4 + 8);
    let field_5c = read_f32(this + 0x5C);
    if !(field_8_3 > field_5c) {
        let field_0 = read_f32(arg5);
        let field_68 = read_f32(this + 0x68);
        if !(field_0 < field_68) {
            return chosen;
        }
    }
    6
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C547C0` (`d_en_bossNP`), 252 bytes.
pub unsafe fn step_through_801c14c0_80c547c0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    let field_114 = read_f32(this + 0x114);
    let field_110 = read_f32(this + 0x110);
    let field_10c = read_f32(this + 0x10C);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD4, -field_110);
    write_f32(this + 0xD0, -field_10c);
    write_f32(this + 0xD8, -field_114);
    write_u8(this + 0xF8, 1);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x24, -field_10c);
    write_f32(stack + 0x28, -field_110);
    write_f32(stack + 0x2C, -field_114);
    write_f32(stack, fsubs(f64::from(-field_10c), f64::from(global)));
    write_f32(stack + 4, fsubs(f64::from(-field_110), f64::from(global)));
    write_f32(stack + 8, fsubs(f64::from(-field_114), f64::from(global)));
    let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, f32, f32, f32, f32, f32, f32, f32, f32) -> f32);
    let result = method_call(stack as u32, fsubs(f64::from(-field_10c), f64::from(global)), -field_10c, global, -field_114, -field_110, -field_10c, fsubs(f64::from(-field_110), f64::from(global)), fsubs(f64::from(-field_114), f64::from(global)));
    write_f32(this + 0xF4, result);
    let field_f8 = u32::from(read_u8(this + 0xF8));
    let result_2 = call3(platform::rel(0x80C5_6240usize), this as u32, 4, field_f8);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    write_f32(this + 0x10C, global_2);
    write_f32(this + 0x110, global_2);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xC4, global_2);
    write_f32(this + 0xC8, global_2);
    write_f32(this + 0xCC, global_2);
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global_2);
    write_f32(stack + 0x20, global_2);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_2);
    write_f32(stack + 0x14, global_2);
    result_2
}

/// Stores 9 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C548C0` (`d_en_bossNP`), 184 bytes.
pub unsafe fn copy_into_0_80c548c0(this: usize, arg4: usize, arg5: usize, value1: f32) -> f32 {
    let field_0 = read_f32(arg4);
    let field_c = read_f32(this + 0xC);
    write_f32(arg4, fsubs(f64::from(fadds(f64::from(field_0), f64::from(value1))), f64::from(field_c)));
    let field_0_2 = read_f32(arg5);
    let field_c_2 = read_f32(this + 0xC);
    let field_8 = read_f32(arg5 + 8);
    write_f32(arg5, fsubs(f64::from(fsubs(f64::from(field_0_2), f64::from(value1))), f64::from(field_c_2)));
    let field_50 = read_f32(this + 0x50);
    let chosen: f32;
    if field_50 < field_8 {
        chosen = field_8;
    } else {
        chosen = field_50;
    }
    write_f32(arg5 + 8, chosen);
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    let field_14 = read_f32(this + 0x14);
    write_f32(arg5 + 8, fsubs(f64::from(chosen), f64::from(field_14)));
    let field_44 = read_f32(this + 0x44);
    let field_14_2 = read_f32(this + 0x14);
    let field_4 = read_f32(arg4 + 4);
    write_f32(arg4 + 8, fsubs(f64::from(field_44), f64::from(field_14_2)));
    let field_10 = read_f32(this + 0x10);
    write_f32(arg4 + 4, fsubs(f64::from(field_4), f64::from(field_10)));
    let field_4_2 = read_f32(arg5 + 4);
    let field_10_2 = read_f32(this + 0x10);
    write_f32(arg5 + 4, fsubs(f64::from(field_4_2), f64::from(field_10_2)));
    let field_8_2 = read_f32(arg4 + 8);
    if field_8_2 < global {
        write_f32(arg4 + 8, global);
    }
    let field_8_3 = read_f32(arg5 + 8);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    if !(field_8_3 > global_2) {
        return field_8_3;
    }
    write_f32(arg5 + 8, global_2);
    field_8_3
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C54980` (`d_en_bossNP`), 68 bytes.
pub unsafe fn copy_into_0_80c54980(_arg3: u32, arg4: usize, arg5: usize) -> f32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x80C5_92B8usize));
    let chosen: f32;
    if field_0 > global {
        chosen = global;
    } else {
        chosen = field_0;
    }
    write_f32(arg4, chosen);
    let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
    let field_0_2 = read_f32(arg5);
    let chosen_2: f32;
    if field_0_2 < global_2 {
        chosen_2 = global_2;
    } else {
        chosen_2 = field_0_2;
    }
    write_f32(arg5, chosen_2);
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C54AB0` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_80100200_80c54ab0(arg3: u32, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1A0) as usize;
    let global = read_u32(0x8042_A18C);
    let field_22c = read_u32(pointer + 0x22C);
    call3(0x8010_0200, stack as u32, global, field_22c);
    let local_10 = read_f32(stack + 8);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    write_f32(stack + 0xC, local_8);
    write_f32(stack + 0x10, local_c);
    write_f32(stack + 0x14, local_10);
    let object_4 = read_u32(arg4 + 4) as usize;
    let method = read_u32(object_4 + 0x7C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call(arg3, arg4 as u32, (stack + 0xC) as u32, local_c, local_8);
    result_2
}

/// Stores 6 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80C54B40` (`d_en_bossNP`), 120 bytes.
pub unsafe fn copy_into_4_80c54b40(this: usize, arg4: usize, arg5: usize) -> f32 {
    let field_8 = read_f32(arg5 + 8);
    let global = read_f32(platform::rel(0x80C7_1158usize));
    let global_2 = read_f32(platform::rel(0x80C7_1160usize));
    let global_3 = read_f32(platform::rel(0x80C7_115Cusize));
    write_f32(this + 4, global_3);
    write_f32(this, global);
    write_f32(this + 8, global_2);
    let field_50 = read_f32(arg4 + 0x50);
    if field_50 <= field_8 {
        let field_44 = read_f32(arg4 + 0x44);
        if field_8 <= field_44 {
            write_f32(this + 8, field_8);
            return field_8;
        }
    }
    let field_8_2 = read_f32(arg5 + 8);
    let field_50_2 = read_f32(arg4 + 0x50);
    if field_8_2 < field_50_2 {
        write_f32(this + 8, field_50_2);
        return field_8_2;
    }
    let field_44_2 = read_f32(arg4 + 0x44);
    if !(field_8_2 > field_44_2) {
        return field_8_2;
    }
    write_f32(this + 8, field_44_2);
    field_8_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C552E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c552e0() {
}

/// Calls `0x80C55DB0`.
///
/// # Original (untabled)
/// - Address: `0x80C552F0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_80c55db0_80c552f0(this: usize) {
    call2(platform::rel(0x80C5_5DB0usize), this as u32, 3);
    write_u32(this + 4, platform::rel(0x80C6_C5C8u32));
}

/// Calls `0x800F1040`.
///
/// # Original (untabled)
/// - Address: `0x80C55390` (`d_en_bossNP`), 96 bytes.
pub unsafe fn call_800f1040_80c55390(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A18C) as usize;
    let field_338c = read_u32(pointer + 0x338C);
    let result = call2(0x800F_1040, ((pointer as u32).wrapping_add(field_338c.wrapping_mul(0xBF8))).wrapping_add(0x1A0), (this + 0x3C) as u32);
    let field_3c = read_f32(this + 0x3C);
    let field_40 = read_f32(this + 0x40);
    let field_44 = read_f32(this + 0x44);
    write_f32(this + 0x24, field_3c);
    write_f32(this + 0x28, field_40);
    write_f32(this + 0x2C, field_44);
    result
}

/// Stores 3 fields, starting at `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80C553F0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_c_80c553f0(this: usize) -> f32 {
    let field_24 = read_f32(this + 0x24);
    let field_28 = read_f32(this + 0x28);
    let field_2c = read_f32(this + 0x2C);
    write_f32(this + 0xC, field_24);
    write_f32(this + 0x10, field_28);
    write_f32(this + 0x14, field_2c);
    field_28
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C55410` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c55410() -> u32 {
    6
}

/// Stores 6 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55420` (`d_en_bossNP`), 60 bytes.
pub unsafe fn copy_into_0_80c55420(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let global = read_f32(0x8037_7DC8);
    write_f32(arg4, global);
    let global_2 = read_f32(0x8037_7DCC);
    write_f32(arg4 + 4, global_2);
    let global_3 = read_f32(0x8037_7DD0);
    write_f32(arg4 + 8, global_3);
    let global_4 = read_f32(0x8037_7DC8);
    write_f32(arg5, global_4);
    let global_5 = read_f32(0x8037_7DCC);
    write_f32(arg5 + 4, global_5);
    let global_6 = read_f32(0x8037_7DD0);
    write_f32(arg5 + 8, global_6);
    0x8037_7DC8
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C55460` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c55460() -> u32 {
    1
}

/// Calls `0x800F1040`.
///
/// # Original (untabled)
/// - Address: `0x80C55470` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_800f1040_80c55470(arg3: u32) -> u32 {
    let pointer = read_u32(0x8042_A18C) as usize;
    let field_338c = read_u32(pointer + 0x338C);
    let result = call2(0x800F_1040, ((pointer as u32).wrapping_add(field_338c.wrapping_mul(0xBF8))).wrapping_add(0x1A0), arg3);
    result
}

/// Stores 3 fields, starting at `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C55530` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_24_80c55530(this: usize) {
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_ac = read_f32(pointer + 0xAC);
    write_f32(this + 0x24, field_ac);
    let field_b0 = read_f32(pointer + 0xB0);
    write_f32(this + 0x28, field_b0);
    let field_b4 = read_f32(pointer + 0xB4);
    write_f32(this + 0x2C, field_b4);
}

/// Stores 3 fields, starting at `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80C55560` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_c_80c55560(this: usize) {
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_ac = read_f32(pointer + 0xAC);
    write_f32(this + 0xC, field_ac);
    let field_b0 = read_f32(pointer + 0xB0);
    write_f32(this + 0x10, field_b0);
    let field_b4 = read_f32(pointer + 0xB4);
    write_f32(this + 0x14, field_b4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55590` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55590() {
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C555A0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c555a0() -> u32 {
    6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C555B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c555b0() {
}

/// Calls `0x80C537C0`.
///
/// # Original (untabled)
/// - Address: `0x80C555C0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_80c537c0_80c555c0(this: usize) {
    call1(platform::rel(0x80C5_37C0usize), this as u32);
    write_u32(this + 4, platform::rel(0x80C6_C4B8u32));
    write_u32(this + 8, 4);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C55610` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c55610(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x80C5_3800usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C55670` (`d_en_bossNP`), 536 bytes.
pub unsafe fn step_through_80c53860_80c55670(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C5_3860usize), this as u32);
    let result_2 = call3(0x800F_AE80, 7, 0x25, 0xFFFF_FFFF);
    if result_2 != 0 {
        let global = read_f32(platform::rel(0x80C5_92D8usize));
        let global_2 = read_f32(platform::rel(0x80C5_92B8usize));
        let field_8c = read_f32(this + 0x8C);
        let field_88 = read_f32(this + 0x88);
        let field_90 = read_f32(this + 0x90);
        write_f32(this + 0x7C, global_2);
        write_f32(this + 0x80, global_2);
        write_f32(this + 0x84, -global);
        write_u8(this + 0xA4, 1);
        write_f32(stack + 0x48, global_2);
        write_f32(stack + 0x4C, global_2);
        write_f32(stack + 0x50, -global);
        write_f32(stack + 0xC, fsubs(f64::from(global_2), f64::from(field_88)));
        write_f32(stack + 0x10, fsubs(f64::from(global_2), f64::from(field_8c)));
        write_f32(stack + 0x14, fsubs(f64::from(-global), f64::from(field_90)));
        let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, f32, f32, f32, f32, f32) -> f32);
        let result_3 = method_call((stack + 0xC) as u32, -global, fsubs(f64::from(-global), f64::from(field_90)), global_2, -global, fsubs(f64::from(global_2), f64::from(field_8c)));
        let global_3 = read_f32(platform::rel(0x80C5_92D8usize));
        let global_4 = read_f32(platform::rel(0x80C5_92B8usize));
        write_f32(this + 0xA0, result_3);
        write_f32(this + 0x88, global_4);
        write_f32(this + 0x8C, global_4);
        write_f32(this + 0x90, -global_3);
        write_f32(stack + 0x3C, global_4);
        write_f32(stack + 0x40, global_4);
        write_f32(stack + 0x44, -global_3);
        write_u32(platform::rel(0x80C6_C81Cusize), 5);
    }
    let global_5 = read_u32(0x8042_A1A0);
    let result_4 = call1(platform::rel(0x8079_95A0usize), global_5);
    let result_5 = call1(0x800F_9840, result_4);
    if result_5 == 3 {
        let global_6 = read_f32(platform::rel(0x80C5_92D8usize));
        let global_7 = read_f32(platform::rel(0x80C5_92B8usize));
        let field_8c_2 = read_f32(this + 0x8C);
        let field_88_2 = read_f32(this + 0x88);
        let field_90_2 = read_f32(this + 0x90);
        write_f32(this + 0x7C, global_7);
        write_f32(this + 0x80, global_7);
        write_f32(this + 0x84, -global_6);
        write_u8(this + 0xA4, 1);
        write_f32(stack + 0x30, global_7);
        write_f32(stack + 0x34, global_7);
        write_f32(stack + 0x38, -global_6);
        write_f32(stack, fsubs(f64::from(global_7), f64::from(field_88_2)));
        write_f32(stack + 4, fsubs(f64::from(global_7), f64::from(field_8c_2)));
        write_f32(stack + 8, fsubs(f64::from(-global_6), f64::from(field_90_2)));
        let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, f32, f32, f32, f32, f32) -> f32);
        let result_6 = method_call(stack as u32, -global_6, fsubs(f64::from(-global_6), f64::from(field_90_2)), global_7, -global_6, fsubs(f64::from(global_7), f64::from(field_8c_2)));
        let global_8 = read_f32(platform::rel(0x80C5_92D8usize));
        let global_9 = read_f32(platform::rel(0x80C5_92B8usize));
        write_f32(this + 0xA0, result_6);
        write_f32(this + 0x88, global_9);
        write_f32(this + 0x8C, global_9);
        write_f32(this + 0x90, -global_8);
        write_u32(platform::rel(0x80C6_C81Cusize), 5);
        let pointer = read_u32(0x8042_A1A0) as usize;
        write_f32(stack + 0x24, global_9);
        let field_22c = read_u32(pointer + 0x22C);
        write_u32(pointer + 0x230, field_22c);
        let field_90_3 = read_f32(this + 0x90);
        let field_8c_3 = read_f32(this + 0x8C);
        let field_88_3 = read_f32(this + 0x88);
        let field_24 = read_f32(this + 0x24);
        let field_28 = read_f32(this + 0x28);
        let field_2c = read_f32(this + 0x2C);
        write_f32(stack + 0x28, global_9);
        write_f32(stack + 0x2C, -global_8);
        write_f32(stack + 0x18, field_88_3);
        write_f32(stack + 0x1C, field_8c_3);
        write_f32(stack + 0x20, field_90_3);
        write_f32(this + 0x24, fadds(f64::from(field_24), f64::from(field_88_3)));
        write_f32(this + 0x28, fadds(f64::from(field_28), f64::from(field_8c_3)));
        write_f32(this + 0x2C, fadds(f64::from(field_2c), f64::from(field_90_3)));
    }
    let pointer_2 = read_u32(0x8042_A1A0) as usize;
    let field_b4 = read_f32(pointer_2 + 0xB4);
    let field_ac = read_f32(pointer_2 + 0xAC);
    let field_b0 = read_f32(pointer_2 + 0xB0);
    write_f32(this + 0x28, field_b0);
    write_f32(stack + 0x54, field_ac);
    write_f32(stack + 0x58, field_b0);
    write_f32(stack + 0x5C, field_b4);
    pointer_2 as u32
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C55890` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80c56270_80c55890(arg3: u32) -> u32 {
    call3(platform::rel(0x80C5_6270usize), arg3, 0x20, 0);
    call1(platform::rel(0x80C5_60B0usize), arg3);
    let result_3 = call3(platform::rel(0x80C5_6270usize), arg3, 0x20, 1);
    result_3
}

/// Calls the virtual method in slot `+0x70`.
///
/// # Original (untabled)
/// - Address: `0x80C55980` (`d_en_bossNP`), 116 bytes.
pub unsafe fn call_slot_70_80c55980(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(this + 4) as usize;
    let field_2c = read_f32(this + 0x2C);
    let method = read_u32(object_4 + 0x70) as usize;
    let field_28 = read_f32(this + 0x28);
    let field_24 = read_f32(this + 0x24);
    write_f32(stack + 0x24, field_24);
    write_f32(stack + 4, field_28);
    write_f32(stack + 0x14, field_2c);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call((stack + 0x18) as u32, this as u32, (this + 0x24) as u32, field_28, field_24);
    let local_20 = read_f32(stack + 0x18);
    write_f32(this + 0x24, local_20);
    let local_24 = read_f32(stack + 0x1C);
    write_f32(this + 0x28, local_24);
    let local_28 = read_f32(stack + 0x20);
    write_f32(this + 0x2C, local_28);
    result
}

/// Calls `0x80C53E80`.
///
/// # Original (untabled)
/// - Address: `0x80C55A00` (`d_en_bossNP`), 144 bytes.
pub unsafe fn call_80c53e80_80c55a00(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8 = read_f32(arg5 + 8);
    let field_4 = read_f32(arg5 + 4);
    let field_0 = read_f32(arg5);
    write_f32(this, field_0);
    write_f32(this + 4, field_4);
    write_f32(this + 8, field_8);
    let method_call = platform::guest_fn!(platform::rel(0x80C5_3E80usize), fn(u32, f32, f32) -> u32);
    let result = method_call(stack as u32, field_4, field_0);
    let local_8 = read_f32(stack);
    write_f32(this, local_8);
    let local_c = read_f32(stack + 4);
    write_f32(this + 4, local_c);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 8, local_10);
    let field_40 = read_f32(arg4 + 0x40);
    if local_c < field_40 {
        write_f32(this + 4, field_40);
    }
    let field_4_2 = read_f32(this + 4);
    let field_4c = read_f32(arg4 + 0x4C);
    if field_4_2 > field_4c {
        write_f32(this + 4, field_4c);
    }
    result
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80C55B00` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_4_80c55b00(this: usize) -> f32 {
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_f32(0x8037_7DD0);
    let global_3 = read_f32(0x8037_7DCC);
    write_f32(this + 4, global_3);
    write_f32(this, global);
    write_f32(this + 8, global_2);
    global_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55B30` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c55b30(this: usize, _arg4: u32, arg5: usize) -> f32 {
    let field_8 = read_f32(arg5 + 8);
    let field_4 = read_f32(arg5 + 4);
    let field_0 = read_f32(arg5);
    write_f32(this, field_0);
    write_f32(this + 4, field_4);
    write_f32(this + 8, field_8);
    field_4
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55B50` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c55b50(this: usize, arg4: usize) -> f32 {
    let field_50 = read_f32(arg4 + 0x50);
    let field_4c = read_f32(arg4 + 0x4C);
    let field_48 = read_f32(arg4 + 0x48);
    write_f32(this, field_48);
    write_f32(this + 4, field_4c);
    write_f32(this + 8, field_50);
    field_4c
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55B70` (`d_en_bossNP`), 40 bytes.
pub unsafe fn copy_into_0_80c55b70(this: usize, arg4: usize) -> f32 {
    let field_44 = read_f32(arg4 + 0x44);
    let field_40 = read_f32(arg4 + 0x40);
    let field_3c = read_f32(arg4 + 0x3C);
    write_f32(this, field_3c);
    write_f32(this + 4, field_40);
    write_f32(this + 8, field_44);
    field_40
}

/// Calls `0x80C50960`.
///
/// # Original (untabled)
/// - Address: `0x80C55B90` (`d_en_bossNP`), 8 bytes.
pub unsafe fn forward_to_80c50960_80c55b90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C5_0960usize), arg3.wrapping_add(0xD0));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55BA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55ba0() {
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C55BB0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c55bb0() -> u32 {
    6
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80C55BC0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_4_80c55bc0(this: usize) -> f32 {
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_f32(0x8037_7DD0);
    let global_3 = read_f32(0x8037_7DCC);
    write_f32(this + 4, global_3);
    write_f32(this, global);
    write_f32(this + 8, global_2);
    global_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55BF0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c55bf0(this: usize, _arg4: u32, arg5: usize) -> f32 {
    let field_8 = read_f32(arg5 + 8);
    let field_4 = read_f32(arg5 + 4);
    let field_0 = read_f32(arg5);
    write_f32(this, field_0);
    write_f32(this + 4, field_4);
    write_f32(this + 8, field_8);
    field_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55C10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55c10() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C55C20` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c55c20() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55C30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55c30() {
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C55C40` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c55c40(this: usize, _arg4: u32, _arg5: u32, arg6: usize) -> f32 {
    let field_8 = read_f32(arg6 + 8);
    let field_4 = read_f32(arg6 + 4);
    let field_0 = read_f32(arg6);
    write_f32(this, field_0);
    write_f32(this + 4, field_4);
    write_f32(this + 8, field_8);
    field_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55C60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55c60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55C70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55c70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55C80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55c80() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C55C90` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c55c90() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55ca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55cb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55cc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55cd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55ce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C55CF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c55cf0() {
}

/// Calls `0x80C00160`.
///
/// # Original (untabled)
/// - Address: `0x80C55D00` (`d_en_bossNP`), 132 bytes.
pub unsafe fn call_80c00160_80c55d00() {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_92F0usize));
    let global_2 = read_f32(platform::rel(0x80C5_92F4usize));
    let global_3 = read_f32(platform::rel(0x80C5_92F8usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x80C6_C49Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x80C6_C4A8usize), global);
    write_f32(platform::rel(0x80C6_C4ACusize), global_2);
    write_f32(platform::rel(0x80C6_C4B0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80C5_5D90u32), platform::rel(0x80C7_1138u32), platform::rel(0x80C6_C490u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x80C7_1144usize), global_5);
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80C55D90` (`d_en_bossNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80c55d90() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80C6_C490u32), platform::rel(0x80C5_0860u32), 0x24, 1);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C55FC0` (`d_en_bossNP`), 216 bytes.
pub unsafe fn step_through_80c56e00_80c55fc0(this: usize) -> u32 {
    call1(platform::rel(0x80C5_6E00usize), this as u32);
    call3(platform::rel(0x80C5_6270usize), this as u32, 0x20, 1);
    call3(platform::rel(0x80C5_6270usize), this as u32, 0x10, 1);
    call3(platform::rel(0x80C5_6270usize), this as u32, 1, 1);
    call3(platform::rel(0x80C5_6270usize), this as u32, 2, 1);
    call3(platform::rel(0x80C5_6270usize), this as u32, 4, 1);
    call3(platform::rel(0x80C5_6270usize), this as u32, 8, 0);
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x3C) as usize;
    call1(method, this as u32);
    let field_24 = read_f32(this + 0x24);
    let field_28 = read_f32(this + 0x28);
    let field_2c = read_f32(this + 0x2C);
    write_f32(this + 0xC, field_24);
    write_f32(this + 0x10, field_28);
    write_f32(this + 0x14, field_2c);
    write_f32(this + 0x30, field_24);
    write_f32(this + 0x34, field_28);
    write_f32(this + 0x38, field_2c);
    let object_4_2 = read_u32(this + 4) as usize;
    let method_2 = read_u32(object_4_2 + 0x40) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32) -> u32);
    let result_9 = method_call(this as u32, field_28, field_24);
    result_9
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C560A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c560a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C56130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c56130() {
}

/// Stores 3 fields, starting at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80C56140` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_18_80c56140(this: usize) -> f32 {
    let field_c = read_f32(this + 0xC);
    let field_10 = read_f32(this + 0x10);
    let field_14 = read_f32(this + 0x14);
    write_f32(this + 0x18, field_c);
    write_f32(this + 0x1C, field_10);
    write_f32(this + 0x20, field_14);
    field_10
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C56160` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_80c562a0_80c56160(this: usize) -> u32 {
    call1(platform::rel(0x80C5_62A0usize), this as u32);
    let field_78 = read_u32(this + 0x78);
    if field_78 & 2 != 0 {
        call1(platform::rel(0x80C5_6720usize), this as u32);
    }
    call1(platform::rel(0x80C5_6910usize), this as u32);
    let field_78_2 = read_u32(this + 0x78);
    if field_78_2 & 4 != 0 {
        call1(platform::rel(0x80C5_6870usize), this as u32);
    }
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x6C) as usize;
    call1(method, this as u32);
    let result_6 = call1(platform::rel(0x80C5_6950usize), this as u32);
    write_u8(this + 0x6C, 0);
    result_6
}

/// Calls `0x80C56390`.
///
/// # Original (untabled)
/// - Address: `0x80C56340` (`d_en_bossNP`), 76 bytes.
pub unsafe fn call_80c56390_80c56340(this: usize) -> u32 {
    let method_call = platform::guest_fn!(platform::rel(0x80C5_6390usize), fn(u32) -> f32);
    let result = method_call(this as u32);
    let field_28 = read_f32(this + 0x28);
    write_f32(this + 0x28, fadds(f64::from(field_28), f64::from(result)));
    let global = read_f32(platform::rel(0x80C7_1174usize));
    write_f32(platform::rel(0x80C7_1174usize), fadds(f64::from(global), f64::from(result)));
    platform::rel(0x80C7_1170u32)
}

/// Stores 7 fields, starting at `+0x1BC`.
///
/// # Original (untabled)
/// - Address: `0x80C565A0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn copy_into_1bc_80c565a0(this: usize, arg4: u32, arg5: usize, value1: f32) -> f32 {
    let field_27c = u32::from(read_u8((((this as u32).wrapping_add(arg4)).wrapping_add(0x27C)) as usize));
    if field_27c != 0 {
        return value1;
    }
    let field_0 = read_f32(arg5);
    let field_4 = read_f32(arg5 + 4);
    let field_8 = read_f32(arg5 + 8);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x1BC)) as usize, field_0);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x1C0)) as usize, field_4);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x1C4)) as usize, field_8);
    let field_24 = read_f32(this + 0x24);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x21C)) as usize, field_24);
    let field_28 = read_f32(this + 0x28);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x220)) as usize, field_28);
    let field_2c = read_f32(this + 0x2C);
    write_f32((((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x224)) as usize, field_2c);
    write_u8((((this as u32).wrapping_add(arg4)).wrapping_add(0x27C)) as usize, 1);
    field_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C56600` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_80c566f0_80c56600(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_27c = u32::from(read_u8((((this as u32).wrapping_add(arg4)).wrapping_add(0x27C)) as usize));
    if field_27c != 0 {
        if arg4 != 0 {
            if arg4 != 7 {
                let chosen: u32;
                if arg4 == 4 {
                    let result = call6(platform::rel(0x80C5_66F0usize), stack as u32, this as u32, ((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x21C), ((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x1BC), arg5, arg5);
                    let local_8 = read_f32(stack);
                    write_f32(this + 0x24, local_8);
                    let local_c = read_f32(stack + 4);
                    write_f32(this + 0x28, local_c);
                    let local_10 = read_f32(stack + 8);
                    write_f32(this + 0x2C, local_10);
                    chosen = result;
                } else {
                    chosen = arg4;
                }
                write_u8((((this as u32).wrapping_add(arg4)).wrapping_add(0x27C)) as usize, 0);
                return chosen;
            }
        }
        let object_4 = read_u32(this + 4) as usize;
        let method = read_u32(object_4 + 0x50) as usize;
        let result_2 = call6(method, (stack + 0xC) as u32, this as u32, arg4, ((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x21C), ((this as u32).wrapping_add(arg4.wrapping_mul(0xC))).wrapping_add(0x1BC), arg5);
        let local_14 = read_f32(stack + 0xC);
        write_f32(this + 0x24, local_14);
        let local_18 = read_f32(stack + 0x10);
        write_f32(this + 0x28, local_18);
        let local_1c = read_f32(stack + 0x14);
        write_f32(this + 0x2C, local_1c);
        write_u8((((this as u32).wrapping_add(arg4)).wrapping_add(0x27C)) as usize, 0);
        return result_2;
    }
    arg4
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C56A10` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_80c56e00_80c56a10(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C5_6E00usize), this as u32);
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x5C) as usize;
    call3(method, stack as u32, this as u32, arg4);
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    write_f32(platform::rel(0x80C7_1158usize), local_8);
    write_f32(platform::rel(0x80C7_115Cusize), local_c);
    write_f32(platform::rel(0x80C7_1160usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80C5_60B0usize), fn(u32, u32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, platform::rel(0x80C7_1158u32), local_c, local_8);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C56AD0` (`d_en_bossNP`), 80 bytes.
pub unsafe fn step_through_virtual_80c56ad0(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x84) as usize;
    let result = call1(method, this as u32);
    let object_4_2 = read_u32(this + 4) as usize;
    let method_2 = read_u32(object_4_2 + 0x54) as usize;
    let result_2 = call2(method_2, this as u32, result);
    result_2
}

/// Calls the virtual method in slot `+0x58`.
///
/// # Original (untabled)
/// - Address: `0x80C56C80` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_58_80c56c80(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x58) as usize;
    let result = call1(method, this as u32);
    result
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C57020` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c57020() -> u32 {
    6
}

/// Calls `0x80C00160`.
///
/// # Original (untabled)
/// - Address: `0x80C57030` (`d_en_bossNP`), 200 bytes.
pub unsafe fn call_80c00160_80c57030() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x80C5_937Cusize));
    let global_3 = read_f32(platform::rel(0x80C5_9380usize));
    let global_4 = read_f32(platform::rel(0x80C5_9384usize));
    write_u32(platform::rel(0x80C6_C804usize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x80C6_C810usize), global_2);
    write_f32(platform::rel(0x80C6_C814usize), global_3);
    write_f32(platform::rel(0x80C6_C818usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80C5_7100u32), platform::rel(0x80C7_1148u32), platform::rel(0x80C6_C7F8u32), global_3, global_2);
    let global_5 = read_f32(platform::rel(0x80C5_932Cusize));
    write_f32(platform::rel(0x80C7_1158usize), global_5);
    let global_6 = read_u32(0x8042_CF84);
    write_f32(platform::rel(0x80C7_115Cusize), global_5);
    write_f32(platform::rel(0x80C7_1160usize), global_5);
    write_f32(platform::rel(0x80C7_1164usize), global_5);
    write_f32(platform::rel(0x80C7_1168usize), global_5);
    write_f32(platform::rel(0x80C7_116Cusize), global_5);
    write_f32(platform::rel(0x80C7_1170usize), global_5);
    write_f32(platform::rel(0x80C7_1174usize), global_5);
    write_f32(platform::rel(0x80C7_1178usize), global_5);
    write_u32(platform::rel(0x80C7_1154usize), global_6);
    platform::rel(0x80C7_1170u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80C57100` (`d_en_bossNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80c57100() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80C6_C7F8u32), platform::rel(0x80C5_0860u32), 0x24, 1);
    result
}
