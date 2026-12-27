//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, read_f32, read_u16, read_u32, read_u8, write_f32, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80600280` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_80600280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x806002F0` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_80600400_806002f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_238 = u32::from(read_u8(this + 0x238));
    let chosen: u32;
    if field_238 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_0400usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let global = read_f32(platform::rel(0x807C_6600usize));
            write_u8(this + 0x238, 1);
            let object_208 = read_u32(this + 0x208) as usize;
            write_u8(this + 0x239, 0);
            let global_2 = read_f32(platform::rel(0x807C_6604usize));
            write_u8(this + 0x23A, 0);
            write_u32(this + 0x248, 3);
            write_u32(this + 0x24C, 0);
            write_u32(this + 0x23C, 0);
            write_f32(this + 0x234, global);
            write_u8(this + 0x7C, 0x85);
            let field_bb = u32::from(read_u8(object_208 + 0xBB));
            write_f32(stack, global_2);
            write_u8(object_208 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            let object_208_2 = read_u32(this + 0x208) as usize;
            write_f32(stack + 4, global_2);
            write_f32(object_208_2 + 0x44, global_2);
            write_f32(object_208_2 + 0x48, global_2);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32) -> u32);
            method_call((this + 0x70) as u32, object_208_2 as u32, 3, 0, object_208 as u32, global);
            let object_20c = read_u32(this + 0x20C) as usize;
            let field_bb_2 = u32::from(read_u8(object_20c + 0xBB));
            write_u8(object_20c + 0xBB, (field_bb_2 & 0xFE) as u8);
            let object_210 = read_u32(this + 0x210) as usize;
            let field_bb_3 = u32::from(read_u8(object_210 + 0xBB));
            write_u8(object_210 + 0xBB, (field_bb_3 & 0xFE) as u8);
            let object_214 = read_u32(this + 0x214) as usize;
            let field_bb_4 = u32::from(read_u8(object_214 + 0xBB));
            write_u8(object_214 + 0xBB, (field_bb_4 & 0xFE) as u8);
            let object_218 = read_u32(this + 0x218) as usize;
            let field_bb_5 = u32::from(read_u8(object_218 + 0xBB));
            write_u8(object_218 + 0xBB, (field_bb_5 & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806004D0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806004d0(arg3: u32) -> u32 {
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
/// - Address: `0x80600540` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_80600600_80600540(this: usize) -> u32 {
    let field_238 = u32::from(read_u8(this + 0x238));
    if field_238 != 0 {
        let field_239 = u32::from(read_u8(this + 0x239));
        if field_239 != 0 {
            call1(platform::rel(0x8060_0600usize), this as u32);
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
/// - Address: `0x806005B0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806005b0(this: usize) -> u32 {
    let field_238 = u32::from(read_u8(this + 0x238));
    if field_238 != 0 {
        let field_239 = u32::from(read_u8(this + 0x239));
        if field_239 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806005F0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806005f0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80600860` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80600860() -> u32 {
    let result = call1(0x8016_28C0, 0x270);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_0890usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80600950` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80600950(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80600BE0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80600be0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80600C70` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_80600d40_80600c70(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    let chosen: u32;
    if field_268 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_0D40usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x268, 1);
            write_u8(this + 0x269, 0);
            write_u8(this + 0x26A, 0);
            write_u8(this + 0x26B, 0);
            write_u8(this + 0x26C, 0);
            write_u8(this + 0x7C, 0x86);
            call4(0x800C_93D0, (this + 0x70) as u32, 4, 0, 0);
            call3(0x800C_93D0, (this + 0x70) as u32, 5, 0);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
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
/// - Address: `0x80600E00` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80600e00(arg3: u32) -> u32 {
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
/// - Address: `0x80600E40` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_800c9560_80600e40(this: usize) -> u32 {
    let field_26c = u32::from(read_u8(this + 0x26C));
    if field_26c != 0 {
        let object_208 = read_u32(this + 0x208) as usize;
        let method = read_u32(object_208 + 0x18) as usize;
        call2(method, (this + 0x208) as u32, platform::rel(0x8082_2918u32));
        write_u8(this + 0x269, 0);
    }
    let field_268 = u32::from(read_u8(this + 0x268));
    if field_268 != 0 {
        let field_269 = u32::from(read_u8(this + 0x269));
        if field_269 != 0 {
            let object_208_2 = read_u32(this + 0x208) as usize;
            let method_2 = read_u32(object_208_2 + 0x10) as usize;
            call1(method_2, (this + 0x208) as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method_3 = read_u32(object_78 + 0x10) as usize;
            call1(method_3, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80600EE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80600ee0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80600EF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80600ef0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80600F00` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80600f00(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    if field_268 != 0 {
        let field_269 = u32::from(read_u8(this + 0x269));
        if field_269 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80600F40` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80600f40(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Stores 4 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80600F50` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_bb_80600f50(this: usize) {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    write_u32(this + 0x250, 1);
    write_u32(this + 0x254, 1);
    write_u8(this + 0x26C, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80600F80` (`d_basesNP`), 120 bytes.
pub unsafe fn call_slot_18_80600f80(this: usize, arg4: u32) -> u32 {
    let field_264 = read_u32(this + 0x264);
    if field_264 == 1 {
        write_u32(this + 0x254, 1);
        let object_248 = read_u32(this + 0x248) as usize;
        write_u32(this + 0x250, 0);
        let field_bb = u32::from(read_u8(object_248 + 0xBB));
        write_u8(object_248 + 0xBB, (field_bb & 0xFE) as u8);
    }
    let field_264_2 = read_u32(this + 0x264);
    if field_264_2 == 3 {
        write_u32(this + 0x254, 0);
        let object_24c = read_u32(this + 0x24C) as usize;
        write_u32(this + 0x250, 1);
        let field_bb_2 = u32::from(read_u8(object_24c + 0xBB));
        write_u8(object_24c + 0xBB, (field_bb_2 & 0xFE) as u8);
    }
    let field_264_3 = read_u32(this + 0x264);
    write_u32(this + 0x260, field_264_3);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_2958u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80601000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80601000() {
}

/// Stores 8 fields, starting at `+0x250`.
///
/// # Original (untabled)
/// - Address: `0x80601190` (`d_basesNP`), 120 bytes.
pub unsafe fn copy_into_250_80601190(this: usize, arg4: u32) {
    let field_250 = read_u32(this + 0x250);
    if field_250 == 1 {
        write_u32(this + 0x250, 2);
    }
    let field_250_2 = read_u32(this + 0x250);
    if field_250_2 == 3 {
        write_u32(this + 0x250, 0);
        let object_248 = read_u32(this + 0x248) as usize;
        let field_bb = u32::from(read_u8(object_248 + 0xBB));
        write_u8(object_248 + 0xBB, (field_bb & 0xFE) as u8);
    }
    let field_254 = read_u32(this + 0x254);
    if field_254 == 1 {
        write_u32(this + 0x254, 2);
    }
    let field_254_2 = read_u32(this + 0x254);
    if field_254_2 == 3 {
        write_u32(this + 0x254, 0);
        let object_24c = read_u32(this + 0x24C) as usize;
        let field_bb_2 = u32::from(read_u8(object_24c + 0xBB));
        write_u8(object_24c + 0xBB, (field_bb_2 & 0xFE) as u8);
    }
    write_u8(this + 0x26A, 0);
    write_u8(this + 0x26B, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806012F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806012f0() {
}

/// Writes fixed values, starting at `+0x258`.
///
/// # Original (untabled)
/// - Address: `0x806014F0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_258_806014f0(this: usize) {
    write_u32(this + 0x258, 0);
    write_u8(this + 0x26A, 0);
}

/// Writes fixed values, starting at `+0x26A`.
///
/// # Original (untabled)
/// - Address: `0x806015F0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_26a_806015f0(this: usize) {
    write_u8(this + 0x26A, 0);
    write_u8(this + 0x269, 0);
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80601600` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80601600() -> u32 {
    1
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80601610` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80601610(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80601670` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80601670(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80601680` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80601680(this: usize) -> u32 {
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
/// - Address: `0x806016A0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806016a0(this: usize) -> u32 {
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
/// - Address: `0x806016C0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806016c0(this: usize) -> u32 {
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
/// - Address: `0x806016E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806016e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806016F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806016f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80601700` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80601700(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80601710` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80601710(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80601720` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80601720(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80601730` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80601730(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80601740` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80601740(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80601750` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80601750(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80601C40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80601c40(this: usize, arg4: u32) -> u32 {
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80601E60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80601e60() {
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80601E70` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80601e70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80601FC0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_802dca98_80601fc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x2A4), platform::rel(0x8060_1CD0u32), 0xC, 4);
        if arg3.wrapping_add(0x228) != 0 {
            if arg3.wrapping_add(0x228) != 0 {
                if arg3.wrapping_add(0x240) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x240), 0);
                }
            }
        }
        call2(0x800C_89A0, arg3.wrapping_add(0x90), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80602060` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_80602160_80602060(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_294 = u32::from(read_u8(this + 0x294));
    let chosen: u32;
    if field_294 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_2160usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let global = read_f32(platform::rel(0x807C_6650usize));
            write_u32(this + 0x80, 0);
            let object_264 = read_u32(this + 0x264) as usize;
            write_u32(this + 0x84, 0);
            let global_2 = read_f32(platform::rel(0x807C_6654usize));
            write_u32(this + 0x88, 0);
            write_u32(this + 0x8C, 0);
            write_u8(this + 0x294, 1);
            write_u8(this + 0x295, 0);
            write_u8(this + 0x296, 0);
            write_u8(this + 0x29B, 0);
            write_u8(this + 0x298, 0);
            write_u8(this + 0x29C, 0);
            write_f32(this + 0x2EC, global);
            write_f32(this + 0x2F0, global);
            write_u8(this + 0x9C, 0x83);
            let field_bb = u32::from(read_u8(object_264 + 0xBB));
            write_f32(stack, global_2);
            write_u8(object_264 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            let object_268 = read_u32(this + 0x268) as usize;
            write_f32(stack + 4, global_2);
            write_f32(object_268 + 0x44, global_2);
            write_f32(object_268 + 0x48, global_2);
            let object_98 = read_u32(this + 0x98) as usize;
            let method = read_u32(object_98 + 0x10) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32) -> u32);
            method_call((this + 0x90) as u32, object_268 as u32, 0, object_264 as u32, global);
            let object_264_2 = read_u32(this + 0x264) as usize;
            let field_bb_2 = u32::from(read_u8(object_264_2 + 0xBB));
            write_u8(object_264_2 + 0xBB, (field_bb_2 & 0xFE) as u8);
            write_u32(this + 0x2E0, 1);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80602220` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80602220(arg3: u32) -> u32 {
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80602260` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_800c9560_80602260(this: usize) -> u32 {
    let field_29c = u32::from(read_u8(this + 0x29C));
    if field_29c != 0 {
        call1(0x800C_9560, (this + 0x90) as u32);
        let object_98 = read_u32(this + 0x98) as usize;
        let method = read_u32(object_98 + 0x10) as usize;
        call1(method, (this + 0x90) as u32);
    } else {
        let field_298 = u32::from(read_u8(this + 0x298));
        if field_298 != 0 {
            let object_228 = read_u32(this + 0x228) as usize;
            let method_2 = read_u32(object_228 + 0x18) as usize;
            call2(method_2, (this + 0x228) as u32, platform::rel(0x8082_2A58u32));
            write_u8(this + 0x295, 0);
        }
        let field_294 = u32::from(read_u8(this + 0x294));
        if field_294 != 0 {
            let field_295 = u32::from(read_u8(this + 0x295));
            if field_295 != 0 {
                let field_29b = u32::from(read_u8(this + 0x29B));
                if field_29b == 0 {
                    let object_228_2 = read_u32(this + 0x228) as usize;
                    let method_3 = read_u32(object_228_2 + 0x10) as usize;
                    call1(method_3, (this + 0x228) as u32);
                }
                call1(0x800C_9560, (this + 0x90) as u32);
                let object_98_2 = read_u32(this + 0x98) as usize;
                let method_4 = read_u32(object_98_2 + 0x10) as usize;
                call1(method_4, (this + 0x90) as u32);
                call1(platform::rel(0x8060_2900usize), this as u32);
            }
        }
    }
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80602350` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80602350(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80602360` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80602360(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80602370` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80602370(this: usize) -> u32 {
    let field_294 = u32::from(read_u8(this + 0x294));
    if field_294 != 0 {
        let field_295 = u32::from(read_u8(this + 0x295));
        if field_295 != 0 {
            call1(0x8000_6EA0, (this + 0x90) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806023B0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806023b0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x90));
    result
}

/// Stores 8 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80602970` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_bb_80602970(this: usize) {
    let object_264 = read_u32(this + 0x264) as usize;
    let global = read_f32(platform::rel(0x807C_6650usize));
    let field_bb = u32::from(read_u8(object_264 + 0xBB));
    write_u8(object_264 + 0xBB, (field_bb & 0xFE) as u8);
    let field_2dc = read_u32(this + 0x2DC);
    write_u8(this + 0x297, 0);
    write_u8(this + 0x298, 0);
    write_u8(this + 0x299, 0);
    write_u8(this + 0x29A, 0);
    write_u8(this + 0x29B, 0);
    write_u32(this + 0x2D8, field_2dc);
    write_f32(this + 0x2EC, global);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806029B0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806029b0(this: usize) -> u32 {
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2A98u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806029D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806029d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806029E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806029e0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806029F0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806029f0(this: usize) -> u32 {
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2AD8u32));
    result
}

/// Writes fixed values, starting at `+0x299`.
///
/// # Original (untabled)
/// - Address: `0x80602D70` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_299_80602d70(this: usize) {
    write_u8(this + 0x299, 0);
    write_u8(this + 0x296, 0);
}

/// Calls `0x80602810`.
///
/// # Original (untabled)
/// - Address: `0x80602D80` (`d_basesNP`), 40 bytes.
pub unsafe fn call_80602810_80602d80(this: usize) -> u32 {
    let global = u32::from(read_u16(0x8042_8732));
    if global == 3 {
        let field_2dc = read_u32(this + 0x2DC);
        write_u32(this + 0x2D8, field_2dc);
    } else {
        write_u32(this + 0x2D8, 0xFFFF_FFFF);
    }
    let result = call1(platform::rel(0x8060_2810usize), this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80602EC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80602ec0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80602ED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80602ed0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80602FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80602fa0() {
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x80603050` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_80603050(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x806031A0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_806031a0(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Stores 3 fields, starting at `+0x264`.
///
/// # Original (untabled)
/// - Address: `0x806031B0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_264_806031b0(this: usize) {
    let object_78 = read_u32(this + 0x78) as usize;
    let field_2e0 = read_u32(this + 0x2E0);
    write_u32(object_78 + 0x264, field_2e0);
    let object_78_2 = read_u32(this + 0x78) as usize;
    write_u8(object_78_2 + 0x269, 1);
    write_u8(this + 0x296, 1);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80603230` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_0_80603230(this: usize) {
    let field_2d8 = read_u32(this + 0x2D8);
    let object_280 = read_u32(this + 0x280) as usize;
    write_u32(((object_280 as u32).wrapping_add(field_2d8 << 2)) as usize, 2);
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x297`.
///
/// # Original (untabled)
/// - Address: `0x80603250` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_297_80603250(this: usize) {
    write_u8(this + 0x297, 0);
    write_u32(this + 0x2A0, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806034C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806034c0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80603520` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80603520(this: usize) -> u32 {
    let object_78 = read_u32(this + 0x78) as usize;
    let field_26a = u32::from(read_u8(object_78 + 0x26A));
    if field_26a != 0 {
        return this as u32;
    }
    let field_2e0 = read_u32(this + 0x2E0);
    write_u32(object_78 + 0x264, field_2e0);
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call3(method, (this + 0x228) as u32, platform::rel(0x8082_2CD8u32), object_78 as u32);
    result
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x80603560` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_80603560(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806037A0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_virtual_806037a0(this: usize) -> u32 {
    let field_297 = u32::from(read_u8(this + 0x297));
    if field_297 != 0 {
        let object_228 = read_u32(this + 0x228) as usize;
        let method = read_u32(object_228 + 0x18) as usize;
        let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2F18u32));
        return result;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let field_29e = u32::from(read_u8(object_74 + 0x29E));
    if field_29e == 0 {
        return this as u32;
    }
    let object_228_2 = read_u32(this + 0x228) as usize;
    let method_2 = read_u32(object_228_2 + 0x18) as usize;
    let result_2 = call2(method_2, (this + 0x228) as u32, platform::rel(0x8082_2D58u32));
    result_2
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x806037F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_806037f0(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x2E4`.
///
/// # Original (untabled)
/// - Address: `0x80603800` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2e4_80603800(this: usize) {
    write_u32(this + 0x2E4, 0x1E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80603810` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80603810(this: usize) -> u32 {
    let field_2e4 = read_u32(this + 0x2E4);
    if field_2e4 != 0 {
        write_u32(this + 0x2E4, field_2e4.wrapping_sub(1));
        return this as u32;
    }
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2D98u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80603850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80603850() {
}

/// Stores 2 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x806039F0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_bb_806039f0(this: usize) {
    let object_264 = read_u32(this + 0x264) as usize;
    let field_bb = u32::from(read_u8(object_264 + 0xBB));
    write_u8(object_264 + 0xBB, (field_bb & 0xFE) as u8);
    write_u8(this + 0x296, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80603BA0` (`d_basesNP`), 72 bytes.
pub unsafe fn call_slot_18_80603ba0(this: usize) -> u32 {
    let field_2d4 = read_u32(this + 0x2D4);
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    let field_263 = u32::from(read_u8(object_80 + 0x263));
    if field_263 != 0 {
        return this as u32;
    }
    let field_262 = u32::from(read_u8(object_80 + 0x262));
    if field_262 != 0 {
        return this as u32;
    }
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2E18u32));
    result
}

/// Stores 4 fields, starting at `+0x267`.
///
/// # Original (untabled)
/// - Address: `0x80603BF0` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_267_80603bf0(this: usize) {
    let field_2d4 = read_u32(this + 0x2D4);
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    write_u8(object_80 + 0x267, 0);
    let field_2ec = read_f32(this + 0x2EC);
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u32(object_7c + 0x24C, 1);
    write_f32(object_7c + 0x234, field_2ec);
    write_u8(this + 0x296, 0);
}

/// Stores 2 fields, starting at `+0x248`.
///
/// # Original (untabled)
/// - Address: `0x80603C30` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_248_80603c30(this: usize) {
    let field_2d4 = read_u32(this + 0x2D4);
    let field_2d8 = read_u32(this + 0x2D8);
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    write_u32(object_80 + 0x248, field_2d8);
    write_u8(this + 0x29A, 1);
}

/// Writes fixed values, starting at `+0x29A`.
///
/// # Original (untabled)
/// - Address: `0x80603D50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_29a_80603d50(this: usize) {
    write_u8(this + 0x29A, 0);
}

/// Stores 9 fields, starting at `+0x22C`.
///
/// # Original (untabled)
/// - Address: `0x80603D60` (`d_basesNP`), 144 bytes.
pub unsafe fn copy_into_22c_80603d60(this: usize) {
    let field_2d4 = read_u32(this + 0x2D4);
    let global = read_f32(platform::rel(0x807C_7C30usize));
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    write_f32(object_80 + 0x22C, global);
    let field_2d4_2 = read_u32(this + 0x2D4);
    let object_80_2 = read_u32((((this as u32).wrapping_add(field_2d4_2 << 2)).wrapping_add(0x80)) as usize) as usize;
    let field_262 = u32::from(read_u8(object_80_2 + 0x262));
    if field_262 == 0 {
        let field_263 = u32::from(read_u8(object_80_2 + 0x263));
        if field_263 == 0 {
            write_u8(object_80_2 + 0x263, 1);
            write_u32(object_80_2 + 0x23C, 3);
            let global_2 = read_f32(platform::rel(0x807C_66D0usize));
            write_u32(object_80_2 + 0x240, 1);
            write_f32(object_80_2 + 0x250, global_2);
            write_u8(object_80_2 + 0x265, 1);
        }
    }
    let field_2d4_3 = read_u32(this + 0x2D4);
    let object_80_3 = read_u32((((this as u32).wrapping_add(field_2d4_3 << 2)).wrapping_add(0x80)) as usize) as usize;
    write_u8(object_80_3 + 0x267, 1);
    let object_74 = read_u32(this + 0x74) as usize;
    write_u8(this + 0x296, 1);
    write_u8(object_74 + 0x29F, 1);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80603DF0` (`d_basesNP`), 72 bytes.
pub unsafe fn call_slot_18_80603df0(this: usize) -> u32 {
    let field_2d4 = read_u32(this + 0x2D4);
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    let field_263 = u32::from(read_u8(object_80 + 0x263));
    if field_263 != 0 {
        return this as u32;
    }
    let field_262 = u32::from(read_u8(object_80 + 0x262));
    if field_262 != 0 {
        return this as u32;
    }
    let object_228 = read_u32(this + 0x228) as usize;
    let method = read_u32(object_228 + 0x18) as usize;
    let result = call2(method, (this + 0x228) as u32, platform::rel(0x8082_2E98u32));
    result
}

/// Stores 5 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80603E40` (`d_basesNP`), 104 bytes.
pub unsafe fn copy_into_0_80603e40(this: usize) {
    let field_2d8 = read_u32(this + 0x2D8);
    let object_280 = read_u32(this + 0x280) as usize;
    write_u32(((object_280 as u32).wrapping_add(field_2d8 << 2)) as usize, 1);
    let field_2d4 = read_u32(this + 0x2D4);
    let object_80 = read_u32((((this as u32).wrapping_add(field_2d4 << 2)).wrapping_add(0x80)) as usize) as usize;
    write_u8(object_80 + 0x267, 1);
    let object_264 = read_u32(this + 0x264) as usize;
    let field_bb = u32::from(read_u8(object_264 + 0xBB));
    write_u8(object_264 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let field_2d8_2 = read_u32(this + 0x2D8);
    let field_7f8399c0 = read_u32(((field_2d8_2 << 2).wrapping_add(platform::rel(0x807C_6640u32))) as usize);
    write_u32(((field_2d8_2 << 2).wrapping_sub(0x7FCA_B1A0)) as usize, field_7f8399c0);
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x80603F90` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_80603f90(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x80604120` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_296_80604120(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Writes fixed values, starting at `+0x23C`.
///
/// # Original (untabled)
/// - Address: `0x806041D0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_23c_806041d0(this: usize) {
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u32(object_7c + 0x23C, 0);
    write_u8(object_7c + 0x239, 0);
    write_u8(this + 0x295, 0);
    write_u8(this + 0x296, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806041F0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806041f0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80604250` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80604250(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80604260` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80604260(this: usize) -> u32 {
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
/// - Address: `0x80604280` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80604280(this: usize) -> u32 {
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
/// - Address: `0x806042A0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806042a0(this: usize) -> u32 {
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
/// - Address: `0x806042C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806042c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806042D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806042d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806042E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806042e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806042F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806042f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80604300` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80604300(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80604310` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80604310(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80604320` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80604320(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80604330` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80604330(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80605340` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80605340(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806053D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806053d0() -> u32 {
    let result = call1(0x8016_28C0, 0x2B8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_5400usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806054C0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806054c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80605610` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80605610(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x20C) != 0 {
            if arg3.wrapping_add(0x20C) != 0 {
                if arg3.wrapping_add(0x224) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x224), 0);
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
/// - Address: `0x806056A0` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_806057b0_806056a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_29c = u32::from(read_u8(this + 0x29C));
    let chosen: u32;
    if field_29c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_57B0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let global = read_f32(platform::rel(0x807C_66D8usize));
            let field_288 = read_u32(this + 0x288);
            write_u8(this + 0x29C, 1);
            let object_248 = read_u32(this + 0x248) as usize;
            write_u8(this + 0x29D, 0);
            let global_2 = read_f32(platform::rel(0x807C_66DCusize));
            write_u8(this + 0x29E, 0);
            write_u8(this + 0x29F, 0);
            write_u8(this + 0x2A0, 0);
            write_u8(this + 0x2A1, 0);
            write_u32(this + 0x28C, 6);
            write_u32(this + 0x290, 6);
            write_u32(this + 0x294, 6);
            write_u32(this + 0x298, 2);
            write_u32(this + 0x284, field_288);
            write_f32(this + 0x2B4, global);
            write_u8(this + 0x7C, 0x84);
            let field_bb = u32::from(read_u8(object_248 + 0xBB));
            write_f32(stack, global_2);
            write_u8(object_248 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            let object_24c = read_u32(this + 0x24C) as usize;
            write_f32(stack + 4, global_2);
            write_f32(object_24c + 0x44, global_2);
            write_f32(object_24c + 0x48, global_2);
            let object_250 = read_u32(this + 0x250) as usize;
            write_f32(object_250 + 0x44, global_2);
            write_f32(object_250 + 0x48, global_2);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
            method_call((this + 0x70) as u32, object_250 as u32, field_288, 2, 6, 0, object_248 as u32, global);
            let object_248_2 = read_u32(this + 0x248) as usize;
            let field_bb_2 = u32::from(read_u8(object_248_2 + 0xBB));
            write_u8(object_248_2 + 0xBB, (field_bb_2 & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80605890` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80605890(arg3: u32) -> u32 {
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806058D0` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_800c9560_806058d0(this: usize) -> u32 {
    let field_2a1 = u32::from(read_u8(this + 0x2A1));
    if field_2a1 != 0 {
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method = read_u32(object_78 + 0x10) as usize;
        call1(method, (this + 0x70) as u32);
    } else {
        let field_2a0 = u32::from(read_u8(this + 0x2A0));
        if field_2a0 != 0 {
            let object_20c = read_u32(this + 0x20C) as usize;
            let method_2 = read_u32(object_20c + 0x18) as usize;
            call2(method_2, (this + 0x20C) as u32, platform::rel(0x8082_2F60u32));
            write_u8(this + 0x29D, 0);
        }
        let field_29c = u32::from(read_u8(this + 0x29C));
        if field_29c != 0 {
            let field_29d = u32::from(read_u8(this + 0x29D));
            if field_29d != 0 {
                let object_20c_2 = read_u32(this + 0x20C) as usize;
                let method_3 = read_u32(object_20c_2 + 0x10) as usize;
                call1(method_3, (this + 0x20C) as u32);
                call1(platform::rel(0x8060_6030usize), this as u32);
                call1(platform::rel(0x8060_60A0usize), this as u32);
                call1(0x800C_9560, (this + 0x70) as u32);
                let object_78_2 = read_u32(this + 0x78) as usize;
                let method_4 = read_u32(object_78_2 + 0x10) as usize;
                call1(method_4, (this + 0x70) as u32);
            }
        }
    }
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806059B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806059b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806059C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806059c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x806059D0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806059d0(this: usize) -> u32 {
    let field_29c = u32::from(read_u8(this + 0x29C));
    if field_29c != 0 {
        let field_29d = u32::from(read_u8(this + 0x29D));
        if field_29d != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80605A10` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80605a10(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806061A0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806061a0(this: usize) -> u32 {
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_2FA0u32));
    result
}

/// Stores 8 fields, starting at `+0x2A4`.
///
/// # Original (untabled)
/// - Address: `0x806061C0` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_2a4_806061c0(this: usize) {
    let global = read_u32(0x8035_4E90);
    write_u32(this + 0x2A4, global);
    let global_2 = read_u32(0x8035_4E94);
    write_u32(this + 0x2A8, global_2);
    let global_3 = read_u32(0x8035_4E9C);
    write_u32(this + 0x2AC, global_3);
    let global_4 = read_u32(0x8035_4E98);
    write_u32(this + 0x2B0, global_4);
    write_u32(this + 0x28C, 6);
    write_u32(this + 0x294, 6);
    write_u8(this + 0x29E, 0);
    write_u8(this + 0x29F, 0);
}

/// Stores 6 fields, starting at `+0x23C`.
///
/// # Original (untabled)
/// - Address: `0x80606200` (`d_basesNP`), 92 bytes.
pub unsafe fn copy_into_23c_80606200(this: usize) -> u32 {
    let object_208 = read_u32(this + 0x208) as usize;
    let field_288 = read_u32(this + 0x288);
    write_u32(object_208 + 0x23C, field_288);
    write_u32(object_208 + 0x248, 3);
    let object_20c = read_u32((((object_208 as u32).wrapping_add(field_288 << 2)).wrapping_add(0x20C)) as usize) as usize;
    let field_bb = u32::from(read_u8(object_20c + 0xBB));
    write_u8(object_20c + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let field_2b4 = read_f32(this + 0x2B4);
    let object_208_2 = read_u32(this + 0x208) as usize;
    write_u32(object_208_2 + 0x24C, 2);
    write_f32(object_208_2 + 0x234, field_2b4);
    let object_248 = read_u32(this + 0x248) as usize;
    let field_bb_2 = u32::from(read_u8(object_248 + 0xBB));
    write_u8(object_248 + 0xBB, ((field_bb_2 & 0xFE) | 1) as u8);
    object_248 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806062E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806062e0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x806062F0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_806062f0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 0, 0);
    result
}

/// Writes fixed values, starting at `+0x29E`.
///
/// # Original (untabled)
/// - Address: `0x80606360` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_29e_80606360(this: usize) {
    write_u8(this + 0x29E, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80606370` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80606370(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806063D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806063d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806063E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806063e0(this: usize) -> u32 {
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
/// - Address: `0x80606400` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80606400(this: usize) -> u32 {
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
/// - Address: `0x80606420` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80606420(this: usize) -> u32 {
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
/// - Address: `0x80606440` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80606440(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80606450` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80606450(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80606460` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80606460(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80606470` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80606470(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80606480` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80606480(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80606490` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80606490(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806064A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806064a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806064B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806064b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80606820` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80606820(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806068B0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806068b0() -> u32 {
    let result = call1(0x8016_28C0, 0xB5C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_68E0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80606B60` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8015f9f0_80606b60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x420) != 0 {
            if arg3.wrapping_add(0x420) != 0 {
                if arg3.wrapping_add(0x438) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x438), 0);
                }
            }
        }
        call2(0x8000_6AF0, arg3.wrapping_add(0x34C), 0xFFFF_FFFF);
        call2(0x8000_6AF0, arg3.wrapping_add(0x278), 0xFFFF_FFFF);
        call2(0x800C_89A0, arg3.wrapping_add(0xE0), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80607070` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80607070(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80607080` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80607080(this: usize) -> u32 {
    let field_b4c = u32::from(read_u8(this + 0xB4C));
    if field_b4c != 0 {
        let field_b4d = u32::from(read_u8(this + 0xB4D));
        if field_b4d != 0 {
            call1(0x8000_6EA0, (this + 0xE0) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80607420` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80607420(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 27 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80607940` (`d_basesNP`), 240 bytes.
pub unsafe fn copy_into_bb_80607940(this: usize) {
    let object_45c = read_u32(this + 0x45C) as usize;
    let field_bb = u32::from(read_u8(object_45c + 0xBB));
    write_u8(object_45c + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let object_74 = read_u32(this + 0x74) as usize;
    write_u8(object_74 + 0x271, 0);
    let object_78 = read_u32(this + 0x78) as usize;
    write_u8(object_78 + 0x271, 0);
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u8(object_7c + 0x28A, 1);
    let object_80 = read_u32(this + 0x80) as usize;
    write_u8(object_80 + 0x28A, 1);
    let object_84 = read_u32(this + 0x84) as usize;
    write_u8(object_84 + 0x28A, 1);
    let object_88 = read_u32(this + 0x88) as usize;
    write_u8(object_88 + 0x28A, 1);
    let object_8c = read_u32(this + 0x8C) as usize;
    write_u8(object_8c + 0x28A, 1);
    let object_90 = read_u32(this + 0x90) as usize;
    write_u8(object_90 + 0x28A, 1);
    let object_94 = read_u32(this + 0x94) as usize;
    write_u8(object_94 + 0x28A, 1);
    let object_98 = read_u32(this + 0x98) as usize;
    write_u8(object_98 + 0x28A, 1);
    let object_9c = read_u32(this + 0x9C) as usize;
    write_u8(object_9c + 0x28A, 1);
    let object_a0 = read_u32(this + 0xA0) as usize;
    write_u8(object_a0 + 0x28A, 1);
    let object_a4 = read_u32(this + 0xA4) as usize;
    write_u8(object_a4 + 0x28A, 1);
    let object_a8 = read_u32(this + 0xA8) as usize;
    write_u8(object_a8 + 0x28A, 1);
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u8(object_ac + 0x28A, 1);
    let object_b0 = read_u32(this + 0xB0) as usize;
    write_u8(object_b0 + 0x28A, 1);
    let object_b4 = read_u32(this + 0xB4) as usize;
    write_u8(object_b4 + 0x28A, 1);
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x28A, 1);
    let object_bc = read_u32(this + 0xBC) as usize;
    write_u8(object_bc + 0x28A, 1);
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0 + 0x28A, 1);
    let object_c4 = read_u32(this + 0xC4) as usize;
    write_u8(object_c4 + 0x28A, 1);
    let object_c8 = read_u32(this + 0xC8) as usize;
    write_u8(object_c8 + 0x28A, 1);
    let object_cc = read_u32(this + 0xCC) as usize;
    write_u8(object_cc + 0x28A, 1);
    let object_d0 = read_u32(this + 0xD0) as usize;
    write_u8(object_d0 + 0x28A, 1);
    let object_d4 = read_u32(this + 0xD4) as usize;
    write_u8(object_d4 + 0x28A, 1);
    let object_d8 = read_u32(this + 0xD8) as usize;
    write_u8(object_d8 + 0x28A, 1);
}

/// Stores 2 fields, starting at `+0xB4D`.
///
/// # Original (untabled)
/// - Address: `0x80607A30` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_b4d_80607a30(this: usize) -> u32 {
    write_u8(this + 0xB4D, 0);
    let object_45c = read_u32(this + 0x45C) as usize;
    let field_bb = u32::from(read_u8(object_45c + 0xBB));
    write_u8(object_45c + 0xBB, (field_bb & 0xFE) as u8);
    object_45c as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80607B00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80607b00() {
}

/// Writes fixed values, starting at `+0xB3C`.
///
/// # Original (untabled)
/// - Address: `0x80607C30` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_b3c_80607c30(this: usize) {
    write_u32(this + 0xB3C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80607C40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80607c40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80607CF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80607cf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80607F70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80607f70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80608030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80608030() {
}

/// Writes fixed values, starting at `+0x271`.
///
/// # Original (untabled)
/// - Address: `0x806080F0` (`d_basesNP`), 232 bytes.
pub unsafe fn reset_271_806080f0(this: usize) -> u32 {
    let object_74 = read_u32(this + 0x74) as usize;
    write_u8(object_74 + 0x271, 0);
    let object_78 = read_u32(this + 0x78) as usize;
    write_u8(object_78 + 0x271, 0);
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u8(object_7c + 0x28A, 1);
    let object_80 = read_u32(this + 0x80) as usize;
    write_u8(object_80 + 0x28A, 1);
    let object_84 = read_u32(this + 0x84) as usize;
    write_u8(object_84 + 0x28A, 1);
    let object_88 = read_u32(this + 0x88) as usize;
    write_u8(object_88 + 0x28A, 1);
    let object_8c = read_u32(this + 0x8C) as usize;
    write_u8(object_8c + 0x28A, 1);
    let object_90 = read_u32(this + 0x90) as usize;
    write_u8(object_90 + 0x28A, 1);
    let object_94 = read_u32(this + 0x94) as usize;
    write_u8(object_94 + 0x28A, 1);
    let object_98 = read_u32(this + 0x98) as usize;
    write_u8(object_98 + 0x28A, 1);
    let object_9c = read_u32(this + 0x9C) as usize;
    write_u8(object_9c + 0x28A, 1);
    let object_a0 = read_u32(this + 0xA0) as usize;
    write_u8(object_a0 + 0x28A, 1);
    let object_a4 = read_u32(this + 0xA4) as usize;
    write_u8(object_a4 + 0x28A, 1);
    let object_a8 = read_u32(this + 0xA8) as usize;
    write_u8(object_a8 + 0x28A, 1);
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u8(object_ac + 0x28A, 1);
    let object_b0 = read_u32(this + 0xB0) as usize;
    write_u8(object_b0 + 0x28A, 1);
    let object_b4 = read_u32(this + 0xB4) as usize;
    write_u8(object_b4 + 0x28A, 1);
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x28A, 1);
    let object_bc = read_u32(this + 0xBC) as usize;
    write_u8(object_bc + 0x28A, 1);
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0 + 0x28A, 1);
    let object_c4 = read_u32(this + 0xC4) as usize;
    write_u8(object_c4 + 0x28A, 1);
    let object_c8 = read_u32(this + 0xC8) as usize;
    write_u8(object_c8 + 0x28A, 1);
    let object_cc = read_u32(this + 0xCC) as usize;
    write_u8(object_cc + 0x28A, 1);
    let object_d0 = read_u32(this + 0xD0) as usize;
    write_u8(object_d0 + 0x28A, 1);
    let object_d4 = read_u32(this + 0xD4) as usize;
    write_u8(object_d4 + 0x28A, 1);
    let object_d8 = read_u32(this + 0xD8) as usize;
    write_u8(object_d8 + 0x28A, 1);
    let object_dc = read_u32(this + 0xDC) as usize;
    write_u32(object_dc + 0x25C, 6);
    object_dc as u32
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806081E0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806081e0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80608240` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80608240(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80608250` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80608250(this: usize) -> u32 {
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
/// - Address: `0x80608270` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80608270(this: usize) -> u32 {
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
/// - Address: `0x80608290` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80608290(this: usize) -> u32 {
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
/// - Address: `0x806082B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806082b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806082C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806082c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806082D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806082d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806082E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806082e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806082F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806082f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80608300` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80608300(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80608310` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80608310(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80608320` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80608320(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80608980` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80608980() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_2168u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806089A0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806089a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80608A40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80608a40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80608AD0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80608ad0() -> u32 {
    let result = call1(0x8016_28C0, 0x274);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_8B00usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80608B50` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_80608b50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xA0), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80608C40`.
///
/// # Original (untabled)
/// - Address: `0x80608BC0` (`d_basesNP`), 128 bytes.
pub unsafe fn call_80608c40_80608bc0(this: usize) -> u32 {
    let field_270 = u32::from(read_u8(this + 0x270));
    let chosen: u32;
    if field_270 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_8C40usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_238 = read_u32(this + 0x238) as usize;
            let field_bb = u32::from(read_u8(object_238 + 0xBB));
            write_u8(object_238 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            write_u8(this + 0xAC, 5);
            write_u8(this + 0x270, 1);
            write_u8(this + 0x271, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80608CD0` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8006c5c0_80608cd0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80608DA0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80608da0(this: usize) -> u32 {
    let field_270 = u32::from(read_u8(this + 0x270));
    if field_270 != 0 {
        let field_271 = u32::from(read_u8(this + 0x271));
        if field_271 != 0 {
            call1(0x8000_6EA0, (this + 0xA0) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80608DE0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80608de0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xA0));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80608EF0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80608ef0() -> u32 {
    let result = call1(0x8016_28C0, 0x28C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_8F20usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80609120` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80609120(arg3: u32, arg4: u32) {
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

/// Calls `0x80609260`.
///
/// # Original (untabled)
/// - Address: `0x806091B0` (`d_basesNP`), 176 bytes.
pub unsafe fn call_80609260_806091b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_288 = u32::from(read_u8(this + 0x288));
    let chosen: u32;
    if field_288 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_9260usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_244 = read_u32(this + 0x244) as usize;
            let global = read_f32(platform::rel(0x807C_6738usize));
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            let global_2 = read_f32(platform::rel(0x807C_673Cusize));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x7C, 6);
            let object_244_2 = read_u32(this + 0x244) as usize;
            write_f32(stack, global);
            write_f32(object_244_2 + 0x2C, global);
            write_f32(object_244_2 + 0x30, global_2);
            write_f32(object_244_2 + 0x34, global);
            write_f32(stack + 4, global_2);
            write_f32(stack + 8, global);
            write_u8(this + 0x288, 1);
            write_u8(this + 0x289, 0);
            write_u8(this + 0x28A, 0);
            write_u8(this + 0x28B, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80609330` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8006c5c0_80609330(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806093E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806093e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x806093F0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806093f0(this: usize) -> u32 {
    let field_288 = u32::from(read_u8(this + 0x288));
    if field_288 != 0 {
        let field_289 = u32::from(read_u8(this + 0x289));
        if field_289 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80609430` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80609430(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80609850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80609850() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806098B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806098b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806098C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806098c0() {
}

/// Writes fixed values, starting at `+0x28B`.
///
/// # Original (untabled)
/// - Address: `0x806098D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_28b_806098d0(this: usize) {
    write_u8(this + 0x28B, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80609950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80609950() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80609960` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80609960() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80609970` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_18_80609970(this: usize) -> u32 {
    write_u8(this + 0x289, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_3200u32));
    result
}

/// Writes fixed values, starting at `+0x28A`.
///
/// # Original (untabled)
/// - Address: `0x80609990` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_28a_80609990(this: usize) {
    write_u8(this + 0x28A, 0);
    write_u8(this + 0x28B, 0);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80609A00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80609a00(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80609A10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80609a10(this: usize) -> u32 {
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
/// - Address: `0x80609A30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80609a30(this: usize) -> u32 {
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
/// - Address: `0x80609A50` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80609a50(this: usize) -> u32 {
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
/// - Address: `0x80609A70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80609a70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80609A80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80609a80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80609A90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80609a90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80609AA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80609aa0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80609AB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80609ab0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80609AC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80609ac0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80609AD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80609ad0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80609AE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80609ae0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80609E50` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80609e50() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_2940u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80609ED0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80609ed0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80609F60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80609f60() -> u32 {
    let result = call1(0x8016_28C0, 0x2E4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_9F90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060A190` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_8060a190(arg3: u32, arg4: u32) {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060A460` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_8060a460(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        let chosen_2: u32;
        if result_2 != 0 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(platform::rel(0x8060_0510usize), result_2);
            chosen_2 = result_3.leading_zeros() >> 5;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060A4C0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_800c9560_8060a4c0(this: usize) -> u32 {
    let field_2d4 = u32::from(read_u8(this + 0x2D4));
    if field_2d4 != 0 {
        let field_2d5 = u32::from(read_u8(this + 0x2D5));
        if field_2d5 != 0 {
            let object_208 = read_u32(this + 0x208) as usize;
            let method = read_u32(object_208 + 0x10) as usize;
            call1(method, (this + 0x208) as u32);
        }
        call1(0x800C_9560, (this + 0x70) as u32);
        call1(platform::rel(0x8060_A5D0usize), this as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8060A540` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8060a540(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8060A550` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8060a550(this: usize) -> u32 {
    let field_2d4 = u32::from(read_u8(this + 0x2D4));
    if field_2d4 != 0 {
        let field_2d5 = u32::from(read_u8(this + 0x2D5));
        if field_2d5 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8060A590` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8060a590(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060AAD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060aad0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060AB90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8060ab90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x800C9500`.
///
/// # Original (untabled)
/// - Address: `0x8060ABA0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9500_8060aba0(arg3: u32) -> u32 {
    let result = call1(0x800C_9500, arg3.wrapping_add(0x70));
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060ABB0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8060abb0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 5, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060AC20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ac20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060ACF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060acf0() {
}

/// Writes fixed values, starting at `+0x2CC`.
///
/// # Original (untabled)
/// - Address: `0x8060AD00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2cc_8060ad00(this: usize) {
    write_u32(this + 0x2CC, 0x3C);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060AD10` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_8060ad10(this: usize) -> u32 {
    let field_2cc = read_u32(this + 0x2CC);
    if field_2cc != 0 {
        write_u32(this + 0x2CC, field_2cc.wrapping_sub(1));
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_33C0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060AD50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ad50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060AEA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060aea0() {
}

/// Writes fixed values, starting at `+0x2CC`.
///
/// # Original (untabled)
/// - Address: `0x8060AEB0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2cc_8060aeb0(this: usize) {
    write_u32(this + 0x2CC, 0x3C);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060AEC0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_8060aec0(this: usize) -> u32 {
    let field_2cc = read_u32(this + 0x2CC);
    if field_2cc != 0 {
        write_u32(this + 0x2CC, field_2cc.wrapping_sub(1));
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_3440u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060AF00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060af00() {
}

/// Writes fixed values, starting at `+0x2C8`.
///
/// # Original (untabled)
/// - Address: `0x8060AF10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2c8_8060af10(this: usize) {
    write_u32(this + 0x2C8, 0);
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060B140` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8060b140(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060B1B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060b1b0() {
}

/// Writes fixed values, starting at `+0x2CC`.
///
/// # Original (untabled)
/// - Address: `0x8060B1C0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_2cc_8060b1c0(this: usize) {
    write_u32(this + 0x2CC, 0x12C);
    write_u32(this + 0x2D0, 0x1E);
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060B3B0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8060b3b0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 4, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060B420` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060b420() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060B430` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8060b430(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 6, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060B4A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060b4a0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8060B4B0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8060b4b0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8060B510` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8060b510(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060B520` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8060b520(this: usize) -> u32 {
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
/// - Address: `0x8060B540` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8060b540(this: usize) -> u32 {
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
/// - Address: `0x8060B560` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8060b560(this: usize) -> u32 {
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
/// - Address: `0x8060B580` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8060b580(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8060B590` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8060b590(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8060B5A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8060b5a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8060B5B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8060b5b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8060B5C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8060b5c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060B5D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8060b5d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8060B5E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8060b5e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8060B5F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8060b5f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060BF40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8060bf40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8060BFD0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8060bfd0() -> u32 {
    let result = call1(0x8016_28C0, 0x378);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_C000usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8060C170` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8060c170(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060C2C0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8015f9f0_8060c2c0(this: usize, arg4: u32) {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060C380` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8060c400_8060c380(this: usize) -> u32 {
    let field_374 = u32::from(read_u8(this + 0x374));
    let chosen: u32;
    if field_374 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_C400usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_36c = read_u32(this + 0x36C) as usize;
            let field_bb = u32::from(read_u8(object_36c + 0xBB));
            write_u8(object_36c + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x374, 1);
            write_u8(this + 0x375, 0);
            write_u8(this + 0x376, 0);
            call4(0x800C_9500, (this + 0x70) as u32, 1, field_bb & 0xFE, object_36c as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8060C670` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8060c670(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8060C680` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8060c680(this: usize) -> u32 {
    let field_374 = u32::from(read_u8(this + 0x374));
    if field_374 != 0 {
        let field_375 = u32::from(read_u8(this + 0x375));
        if field_375 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8060C6C0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8060c6c0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C7C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c7c0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060C7D0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_8060c7d0(this: usize) -> u32 {
    let object_330 = read_u32(this + 0x330) as usize;
    let method = read_u32(object_330 + 0x18) as usize;
    let result = call2(method, (this + 0x330) as u32, platform::rel(0x8082_35C0u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060C7F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8060c7f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c800() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060C810` (`d_basesNP`), 36 bytes.
pub unsafe fn call_800c92f0_8060c810(this: usize) -> u32 {
    let object_36c = read_u32(this + 0x36C) as usize;
    let field_bb = u32::from(read_u8(object_36c + 0xBB));
    write_u8(object_36c + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let result = call4(0x800C_92F0, (this + 0x70) as u32, 0, 0, object_36c as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C8A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c8a0() {
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x8060C8B0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c9380_8060c8b0(this: usize) -> u32 {
    write_u8(this + 0x376, 0);
    let result = call2(0x800C_9380, (this + 0x70) as u32, 1);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060C8D0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8060c8d0(this: usize) -> u32 {
    let field_376 = u32::from(read_u8(this + 0x376));
    if field_376 == 0 {
        return this as u32;
    }
    let object_330 = read_u32(this + 0x330) as usize;
    let method = read_u32(object_330 + 0x18) as usize;
    let result = call2(method, (this + 0x330) as u32, platform::rel(0x8082_3640u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C900` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C9D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c9d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C9E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c9e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060C9F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060c9f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060CA00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ca00() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8060CA10` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8060ca10(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8060CA70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8060ca70(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060CA80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8060ca80(this: usize) -> u32 {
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
/// - Address: `0x8060CAA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8060caa0(this: usize) -> u32 {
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
/// - Address: `0x8060CAC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8060cac0(this: usize) -> u32 {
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
/// - Address: `0x8060CAE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8060cae0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8060CAF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8060caf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8060CB00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8060cb00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8060CB10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8060cb10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8060CB20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8060cb20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060CB30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8060cb30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8060CB40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8060cb40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8060CB50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8060cb50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060D040` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8060d040(this: usize, arg4: u32) -> u32 {
    // The virtual call below inherits r4 from the string search.
    let search = platform::guest_fn!(0x802E_1C40, fn(u32, u32) -> u64);
    let pair = search(arg4, 0x3A);
    let result = (pair >> 32) as u32;
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call2(method, this as u32, pair as u32);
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
/// - Address: `0x8060D0D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8060d0d0() -> u32 {
    let result = call1(0x8016_28C0, 0x278);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_D100usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060D300` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_8060d300(arg3: u32, arg4: u32) {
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

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8060D690` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8060d690(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8060D6A0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8060d6a0(this: usize) -> u32 {
    let field_270 = u32::from(read_u8(this + 0x270));
    if field_270 != 0 {
        let field_271 = u32::from(read_u8(this + 0x271));
        if field_271 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8060D6E0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8060d6e0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060D730` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060d730() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060D7E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8060d7e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060D7F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060d7f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060D800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060d800() {
}

/// Writes fixed values, starting at `+0x268`.
///
/// # Original (untabled)
/// - Address: `0x8060D870` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_268_8060d870(this: usize) {
    write_u32(this + 0x268, 0);
    write_u32(this + 0x26C, 0xFFFF_FFFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060D970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060d970() {
}

/// Writes fixed values, starting at `+0x274`.
///
/// # Original (untabled)
/// - Address: `0x8060D980` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_274_8060d980(this: usize) {
    write_u8(this + 0x274, 1);
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8060DB10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_8060db10() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 4);
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8060DB20` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c92f0_8060db20(this: usize) -> u32 {
    let field_268 = read_u32(this + 0x268);
    let result = call3(0x800C_92F0, (this + 0x70) as u32, field_268.wrapping_add(0xA), 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060DBA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060dba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060DC80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060dc80() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8060DC90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8060dc90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8060DCA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8060dca0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8060DCB0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8060dcb0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8060DD10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8060dd10(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060DD20` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8060dd20(this: usize) -> u32 {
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
/// - Address: `0x8060DD40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8060dd40(this: usize) -> u32 {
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
/// - Address: `0x8060DD60` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8060dd60(this: usize) -> u32 {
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
/// - Address: `0x8060DD80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8060dd80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8060DD90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8060dd90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8060DDA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8060dda0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060DDB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8060ddb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8060DDC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8060ddc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8060DDD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8060ddd0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8060E370` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8060e370() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_3C18u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060E3F0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8060e3f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8060E480` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8060e480() -> u32 {
    let result = call1(0x8016_28C0, 0x388);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_E4B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8060E5A0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8060e5a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060E6F0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8015f9f0_8060e6f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x334) as u32) != 0 {
            if ((this + 0x334) as u32) != 0 {
                if ((this + 0x34C) as u32) != 0 {
                    call2(0x8015_F9F0, (this + 0x34C) as u32, 0);
                }
            }
        }
        if ((this + 0x20C) as u32) != 0 {
            write_u32(this + 0x20C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x20C) as u32, 0x8032_9958);
            if ((this + 0x20C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x20C) as u32, 0);
            }
        }
        call2(0x800C_89A0, (this + 0x74) as u32, 0xFFFF_FFFF);
        call2(0x8006_C490, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Calls `0x8060E840`.
///
/// # Original (untabled)
/// - Address: `0x8060E7B0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_8060e840_8060e7b0(this: usize) -> u32 {
    let field_378 = u32::from(read_u8(this + 0x378));
    let chosen: u32;
    if field_378 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_E840usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_370 = read_u32(this + 0x370) as usize;
            let field_bb = u32::from(read_u8(object_370 + 0xBB));
            write_u8(object_370 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x80, 0x12);
            write_u8(this + 0x378, 1);
            write_u8(this + 0x379, 0);
            write_u8(this + 0x37A, 0);
            write_u32(this + 0x384, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060E960` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c9560_8060e960(this: usize) -> u32 {
    let field_378 = u32::from(read_u8(this + 0x378));
    if field_378 != 0 {
        let field_379 = u32::from(read_u8(this + 0x379));
        if field_379 != 0 {
            let field_37a = u32::from(read_u8(this + 0x37A));
            if field_37a == 0 {
                let object_334 = read_u32(this + 0x334) as usize;
                let method = read_u32(object_334 + 0x10) as usize;
                call1(method, (this + 0x334) as u32);
                call1(0x800C_9560, (this + 0x74) as u32);
            }
            let object_7c = read_u32(this + 0x7C) as usize;
            let method_2 = read_u32(object_7c + 0x10) as usize;
            call1(method_2, (this + 0x74) as u32);
            call1(platform::rel(0x8060_EA50usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8060E9F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8060e9f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8060EA00` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8060ea00(this: usize) -> u32 {
    let field_378 = u32::from(read_u8(this + 0x378));
    if field_378 != 0 {
        let field_379 = u32::from(read_u8(this + 0x379));
        if field_379 != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8060EA40` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8060ea40(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060EB40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060eb40() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060EBE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8060ebe0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060EBF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ebf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060ECC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ecc0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060ED10` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_8060ed10(this: usize) -> u32 {
    let field_37c = read_u32(this + 0x37C);
    let field_380 = read_u32(this + 0x380);
    write_u32(this + 0x37C, field_37c.wrapping_add(1));
    if (field_37c.wrapping_add(1) as i32) < (field_380 as i32) {
        return this as u32;
    }
    let object_334 = read_u32(this + 0x334) as usize;
    let method = read_u32(object_334 + 0x18) as usize;
    let result = call2(method, (this + 0x334) as u32, platform::rel(0x8082_3910u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060ED50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ed50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8060EE30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8060ee30() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8060EE40` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8060ee40(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8060EEA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8060eea0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060EEB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8060eeb0(this: usize) -> u32 {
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
/// - Address: `0x8060EED0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8060eed0(this: usize) -> u32 {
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
/// - Address: `0x8060EEF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8060eef0(this: usize) -> u32 {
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
/// - Address: `0x8060EF10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8060ef10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8060EF20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8060ef20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8060EF30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8060ef30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8060EF40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8060ef40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8060EF50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8060ef50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8060EF60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8060ef60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8060EF70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8060ef70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8060EF80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8060ef80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060F3D0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8060f3d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8060F460` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8060f460() -> u32 {
    let result = call1(0x8016_28C0, 0xE54);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8060_F490usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8060F5F0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8060f5f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060F740` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_8015f9f0_8060f740(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0xD9C) != 0 {
            if arg3.wrapping_add(0xD9C) != 0 {
                if arg3.wrapping_add(0xDB4) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0xDB4), 0);
                }
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x7D4), platform::rel(0x8060_C0F0u32), 0x128, 5);
        call4(0x802D_CA98, arg3.wrapping_add(0x20C), platform::rel(0x8060_C0F0u32), 0x128, 5);
        call2(0x800C_89A0, arg3.wrapping_add(0x74), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060F800` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8060f8b0_8060f800(this: usize) -> u32 {
    let field_e48 = u32::from(read_u8(this + 0xE48));
    let chosen: u32;
    if field_e48 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8060_F8B0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let global = read_f32(platform::rel(0x807C_69F8usize));
            write_u8(this + 0x80, 9);
            let object_ddc = read_u32(this + 0xDDC) as usize;
            write_u8(this + 0xE48, 1);
            write_u8(this + 0xE49, 0);
            write_u8(this + 0xE4A, 0);
            write_u8(this + 0xE4B, 0);
            write_u8(this + 0xE4C, 0);
            write_f32(this + 0xE40, global);
            write_u8(this + 0xE4F, 0);
            write_u8(this + 0xE50, 1);
            let field_bb = u32::from(read_u8(object_ddc + 0xBB));
            write_u8(object_ddc + 0xBB, (field_bb & 0xFE) as u8);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method = read_u32(object_7c + 0x10) as usize;
            call3(method, (this + 0x74) as u32, object_ddc as u32, 1);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060F9F0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_8060f9f0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        let chosen_2: u32;
        if result_2 != 0 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(platform::rel(0x8060_0510usize), result_2);
            chosen_2 = result_3.leading_zeros() >> 5;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8060FA50` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80610510_8060fa50(this: usize) -> u32 {
    let field_e4c = u32::from(read_u8(this + 0xE4C));
    if field_e4c != 0 {
        write_u8(this + 0xE4C, 0);
        call1(platform::rel(0x8061_0510usize), this as u32);
    }
    let field_e48 = u32::from(read_u8(this + 0xE48));
    if field_e48 != 0 {
        let field_e49 = u32::from(read_u8(this + 0xE49));
        if field_e49 != 0 {
            let object_d9c = read_u32(this + 0xD9C) as usize;
            let method = read_u32(object_d9c + 0x10) as usize;
            call1(method, (this + 0xD9C) as u32);
            call1(0x800C_9560, (this + 0x74) as u32);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method_2 = read_u32(object_7c + 0x10) as usize;
            call1(method_2, (this + 0x74) as u32);
            call1(platform::rel(0x8060_FB50usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8060FAF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8060faf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8060FB00` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8060fb00(this: usize) -> u32 {
    let field_e48 = u32::from(read_u8(this + 0xE48));
    if field_e48 != 0 {
        let field_e49 = u32::from(read_u8(this + 0xE49));
        if field_e49 != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8060FB40` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8060fb40(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060FD90` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_8060fd90(this: usize) -> u32 {
    let object_d9c = read_u32(this + 0xD9C) as usize;
    let method = read_u32(object_d9c + 0x18) as usize;
    let result = call2(method, (this + 0xD9C) as u32, platform::rel(0x8082_3998u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8060FDB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8060fdb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 3 fields, starting at `+0x44`.
///
/// # Original (untabled)
/// - Address: `0x8060FDC0` (`d_basesNP`), 68 bytes.
pub unsafe fn copy_into_44_8060fdc0(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_6A18usize));
    let object_ddc = read_u32(this + 0xDDC) as usize;
    let global_2 = read_f32(platform::rel(0x807C_6A1Cusize));
    write_f32(object_ddc + 0x44, global);
    write_f32(object_ddc + 0x48, global_2);
    let object_ddc_2 = read_u32(this + 0xDDC) as usize;
    write_f32(stack, global);
    let field_bb = u32::from(read_u8(object_ddc_2 + 0xBB));
    write_f32(stack + 4, global_2);
    write_u8(object_ddc_2 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    object_ddc_2 as u32
}

/// Writes fixed values, starting at `+0xDD8`.
///
/// # Original (untabled)
/// - Address: `0x8060FE10` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_dd8_8060fe10(this: usize) {
    write_u32(this + 0xDD8, 0);
    write_u8(this + 0xE4D, 0);
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8060FF60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_8060ff60() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 1);
    result
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x80610010` (`d_basesNP`), 16 bytes.
pub unsafe fn call_800b44d0_80610010(this: usize) -> u32 {
    let field_de0 = read_u32(this + 0xDE0);
    let result = call3(0x800B_44D0, field_de0, 1, 0);
    result
}

/// Writes fixed values, starting at `+0xE4D`.
///
/// # Original (untabled)
/// - Address: `0x806100F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_e4d_806100f0(this: usize) {
    write_u8(this + 0xE4D, 0);
}

/// Writes fixed values, starting at `+0xE4D`.
///
/// # Original (untabled)
/// - Address: `0x806101B0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_e4d_806101b0(this: usize) {
    write_u8(this + 0xE4D, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80610200` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_80610200(this: usize) -> u32 {
    let object_d9c = read_u32(this + 0xD9C) as usize;
    let method = read_u32(object_d9c + 0x18) as usize;
    let result = call2(method, (this + 0xD9C) as u32, platform::rel(0x8082_3998u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80610220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80610220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80610310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80610310() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806106E0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806106e0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80610740` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80610740(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80610750` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80610750(this: usize) -> u32 {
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
/// - Address: `0x80610770` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80610770(this: usize) -> u32 {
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
/// - Address: `0x80610790` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80610790(this: usize) -> u32 {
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
/// - Address: `0x806107B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806107b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806107C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806107c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806107D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806107d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806107E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806107e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806107F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806107f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80610800` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80610800(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80610810` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80610810(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80610820` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80610820(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80610E80` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80610e80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80610F10` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80610f10() -> u32 {
    let result = call1(0x8016_28C0, 0x264);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_0F40usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80611140` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_80611140(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xB0), 0xFFFF_FFFF);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806111D0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_80611270_806111d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_258 = u32::from(read_u8(this + 0x258));
    let chosen: u32;
    if field_258 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_1270usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x258, 1);
            write_u8(this + 0x259, 0);
            write_u8(this + 0x25B, 0);
            call1(0x800B_50F0, stack as u32);
            call3(0x800C_93D0, (this + 0xB0) as u32, 0, 0);
            write_u8(this + 0xBC, 0x87);
            let object_248 = read_u32(this + 0x248) as usize;
            let field_bb = u32::from(read_u8(object_248 + 0xBB));
            write_u8(object_248 + 0xBB, (field_bb & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80611370` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_80611370(this: usize) -> u32 {
    let field_258 = u32::from(read_u8(this + 0x258));
    if field_258 != 0 {
        let field_259 = u32::from(read_u8(this + 0x259));
        if field_259 != 0 {
            let object_74 = read_u32(this + 0x74) as usize;
            let method = read_u32(object_74 + 0x10) as usize;
            call1(method, (this + 0x74) as u32);
            call1(0x800C_9560, (this + 0xB0) as u32);
            let object_b8 = read_u32(this + 0xB8) as usize;
            let method_2 = read_u32(object_b8 + 0x10) as usize;
            call1(method_2, (this + 0xB0) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806113E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806113e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x806113F0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806113f0(this: usize) -> u32 {
    let field_258 = u32::from(read_u8(this + 0x258));
    if field_258 != 0 {
        let field_259 = u32::from(read_u8(this + 0x259));
        if field_259 != 0 {
            call1(0x8000_6EA0, (this + 0xB0) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80611430` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80611430(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xB0));
    result
}

/// Writes fixed values, starting at `+0x25B`.
///
/// # Original (untabled)
/// - Address: `0x80611440` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_25b_80611440(this: usize) {
    write_u8(this + 0x25B, 0);
    write_u8(this + 0x25C, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80611450` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80611450(this: usize) -> u32 {
    let field_25a = u32::from(read_u8(this + 0x25A));
    if field_25a == 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_3B68u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80611480` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80611480(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x25A`.
///
/// # Original (untabled)
/// - Address: `0x80611490` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_25a_80611490(this: usize) {
    write_u8(this + 0x25A, 0);
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x80611650` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c9380_80611650(this: usize) -> u32 {
    write_u8(this + 0x25C, 0);
    let result = call2(0x800C_9380, (this + 0xB0) as u32, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80611670` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80611670() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80611680` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80611680(this: usize) -> u32 {
    let field_25b = u32::from(read_u8(this + 0x25B));
    if field_25b == 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_3BE8u32));
    result
}

/// Writes fixed values, starting at `+0x25B`.
///
/// # Original (untabled)
/// - Address: `0x806116B0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_25b_806116b0(this: usize) {
    write_u8(this + 0x25B, 0);
}

/// Stores 3 fields, starting at `+0x25C`.
///
/// # Original (untabled)
/// - Address: `0x80611770` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_25c_80611770(this: usize) {
    write_u8(this + 0x25C, 0);
    let object_248 = read_u32(this + 0x248) as usize;
    write_u8(this + 0x259, 0);
    let field_bb = u32::from(read_u8(object_248 + 0xBB));
    write_u8(object_248 + 0xBB, (field_bb & 0xFE) as u8);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806117F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806117f0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80611800` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80611800(this: usize) -> u32 {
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
/// - Address: `0x80611820` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80611820(this: usize) -> u32 {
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
/// - Address: `0x80611840` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80611840(this: usize) -> u32 {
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
/// - Address: `0x80611860` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80611860(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80611870` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80611870(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80611880` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80611880(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80611890` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80611890(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806118A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806118a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806118B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806118b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806118C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806118c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806118D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806118d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80611D40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80611d40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80611DD0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80611dd0() -> u32 {
    let result = call1(0x8016_28C0, 0x254);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_1E00usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612000` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80612000(arg3: u32, arg4: u32) {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612090` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_80612130_80612090(this: usize) -> u32 {
    let field_24c = u32::from(read_u8(this + 0x24C));
    let chosen: u32;
    if field_24c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_2130usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x7C, 0x95);
            call1(0x800C_9500, (this + 0x70) as u32);
            call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x24C, 1);
            write_u8(this + 0x24D, 0);
            write_u8(this + 0x24E, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612210` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_800c9560_80612210(this: usize) -> u32 {
    let field_24c = u32::from(read_u8(this + 0x24C));
    if field_24c != 0 {
        let field_24e = u32::from(read_u8(this + 0x24E));
        if field_24e != 0 {
            let object_208 = read_u32(this + 0x208) as usize;
            let method = read_u32(object_208 + 0x10) as usize;
            call1(method, (this + 0x208) as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method_2 = read_u32(object_78 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(platform::rel(0x8061_22F0usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80612290` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80612290(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x806122A0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806122a0(this: usize) -> u32 {
    let field_24c = u32::from(read_u8(this + 0x24C));
    if field_24c != 0 {
        let field_24e = u32::from(read_u8(this + 0x24E));
        if field_24e != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806122E0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806122e0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80612300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80612300() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80612380` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80612380(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80612390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80612390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80612450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80612450() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806124A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806124a0(this: usize) -> u32 {
    let field_250 = read_u32(this + 0x250);
    write_u32(this + 0x250, field_250.wrapping_add(1));
    if (field_250.wrapping_add(1) as i32) < (0xB4u32 as i32) {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_3CF0u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x806124D0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_806124d0(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 1);
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x806124E0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_806124e0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 2, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80612560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80612560() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80612570` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80612570(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806125D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806125d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806125E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806125e0(this: usize) -> u32 {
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
/// - Address: `0x80612600` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80612600(this: usize) -> u32 {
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
/// - Address: `0x80612620` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80612620(this: usize) -> u32 {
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
/// - Address: `0x80612640` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80612640(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80612650` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80612650(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80612660` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80612660(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80612670` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80612670(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80612680` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80612680(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80612690` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80612690(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806126A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806126a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806126B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806126b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612AE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80612ae0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80612B70` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80612b70() -> u32 {
    let result = call1(0x8016_28C0, 0x2AC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_2BA0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612DA0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80612da0(arg3: u32, arg4: u32) {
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

/// Calls `0x80612EC0`.
///
/// # Original (untabled)
/// - Address: `0x80612E30` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80612ec0_80612e30(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    let chosen: u32;
    if field_278 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_2EC0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x7C, 0x96);
            write_u8(this + 0x278, 1);
            write_u8(this + 0x279, 0);
            write_u8(this + 0x27A, 0);
            write_u8(this + 0x27B, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80612FA0` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_8006c5c0_80612fa0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    if result != 0 {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        if result_2 == 0 {
            let result_3 = call1(platform::rel(0x8060_0510usize), result_2);
            if result_3 == 0 {
                let result_4 = call1(0x8010_7F10, result_3);
                let field_c = read_u32(result_4.wrapping_add(0xC) as usize);
                let chosen: u32;
                if field_c != 1 {
                    let field_8 = read_u32(result_4.wrapping_add(8) as usize);
                    let chosen_2: u32;
                    if field_8 != 1 {
                        chosen_2 = 0;
                    } else {
                        chosen_2 = 1;
                    }
                    chosen = chosen_2;
                } else {
                    chosen = 1;
                }
                let chosen_3: u32;
                let chosen_4: u32;
                if chosen == 0 {
                    if field_c != 5 {
                        let field_8_2 = read_u32(result_4.wrapping_add(8) as usize);
                        if field_8_2 != 5 {
                            let chosen_5: u32;
                            if 0 == 0 {
                                chosen_5 = 0;
                            } else {
                                chosen_5 = 1;
                            }
                            if chosen_5 == 0 {
                                let result_5 = call4(0x8010_7F10, result_4, 0, chosen_5, field_c);
                                let result_6 = call1(0x8010_8330, result_5);
                                if result_6 == 0 {
                                    return 1;
                                }
                            }
                            return 0;
                        }
                    }
                    let chosen_6: u32;
                    if 1 == 0 {
                        chosen_6 = 0;
                    } else {
                        chosen_6 = 1;
                    }
                    chosen_3 = 1;
                    chosen_4 = chosen_6;
                } else {
                    chosen_3 = chosen;
                    chosen_4 = 1;
                }
                if chosen_4 == 0 {
                    let result_7 = call4(0x8010_7F10, result_4, chosen_3, chosen_4, field_c);
                    let result_8 = call1(0x8010_8330, result_7);
                    if result_8 == 0 {
                        return 1;
                    }
                }
                return 0;
            }
        }
    }
    0
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80613080` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_800c9560_80613080(this: usize) -> u32 {
    let field_279 = u32::from(read_u8(this + 0x279));
    if field_279 != 0 {
        let field_27b = u32::from(read_u8(this + 0x27B));
        if field_27b != 0 {
            write_u8(this + 0x27B, 0);
            let object_208 = read_u32(this + 0x208) as usize;
            let method = read_u32(object_208 + 0x18) as usize;
            call2(method, (this + 0x208) as u32, platform::rel(0x8082_3DB0u32));
        }
        let object_208_2 = read_u32(this + 0x208) as usize;
        let method_2 = read_u32(object_208_2 + 0x10) as usize;
        call1(method_2, (this + 0x208) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_3 = read_u32(object_78 + 0x10) as usize;
        call1(method_3, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80613120` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80613120(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80613130` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80613130(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80613140` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80613140(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    if field_278 != 0 {
        let field_279 = u32::from(read_u8(this + 0x279));
        if field_279 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613370` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613370() {
}

/// Writes fixed values, starting at `+0xB5B`.
///
/// # Original (untabled)
/// - Address: `0x80613500` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_b5b_80613500() -> u32 {
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xB5B, 1);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613520() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806135D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806135d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806135E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806135e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613650` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613650() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613660` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613660() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613670` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613670() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806138E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806138e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613940` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613940() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80613950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80613950() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806139C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806139c0() {
}

/// Writes fixed values, starting at `+0xB5B`.
///
/// # Original (untabled)
/// - Address: `0x80613AB0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_b5b_80613ab0() -> u32 {
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xB5B, 0);
    pointer as u32
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80613AD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80613ad0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80613AE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80613ae0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80613AF0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80613af0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80613B50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80613b50(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80613B60` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80613b60(this: usize) -> u32 {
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
/// - Address: `0x80613B80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80613b80(this: usize) -> u32 {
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
/// - Address: `0x80613BA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80613ba0(this: usize) -> u32 {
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
/// - Address: `0x80613BC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80613bc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80613BD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80613bd0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80613BE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80613be0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80613BF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80613bf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80613C00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80613c00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80613C10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80613c10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80614270` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80614270(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80614300` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80614300() -> u32 {
    let result = call1(0x8016_28C0, 0x278);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_4330usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806143F0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806143f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80614540` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80614540(arg3: u32, arg4: u32) {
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
/// - Address: `0x806145D0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80614680_806145d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_274 = u32::from(read_u8(this + 0x274));
    let chosen: u32;
    if field_274 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_4680usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_248 = read_u32(this + 0x248) as usize;
            let field_bb = u32::from(read_u8(object_248 + 0xBB));
            write_u8(object_248 + 0xBB, (field_bb & 0xFE) as u8);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb_2 = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb_2 & 0xFE) as u8);
            write_u8(this + 0x7C, 0x94);
            write_u8(this + 0x274, 1);
            write_u8(this + 0x275, 0);
            call5(0x800B_50F0, stack as u32, 1, 0x94, field_bb_2 & 0xFE, object_244 as u32);
            let object_24c = read_u32(this + 0x24C) as usize;
            let local_8 = read_f32(stack);
            write_f32(object_24c + 0x44, local_8);
            let local_c = read_f32(stack + 4);
            write_f32(object_24c + 0x48, local_c);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80614790` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_806148f0_80614790(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A440) as usize;
    let vtable = read_u32(pointer) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, pointer as u32);
    if result.wrapping_sub(1).leading_zeros() >> 5 != 0 {
        let field_274 = u32::from(read_u8(this + 0x274));
        if field_274 != 0 {
            let global = read_u32(0x8042_A204);
            if global == 3 {
                let pointer_2 = read_u32(0x8042_A468) as usize;
                let vtable_2 = read_u32(pointer_2) as usize;
                let method_2 = read_u32(vtable_2 + 0x20) as usize;
                let result_2 = call2(method_2, pointer_2 as u32, 0x7F1F);
                if result_2 == 0 {
                    call1(platform::rel(0x8061_48F0usize), this as u32);
                    return 1;
                }
                write_u8(this + 0x276, 1);
                call1(platform::rel(0x8061_4CC0usize), this as u32);
            } else {
                let object_208 = read_u32(this + 0x208) as usize;
                let method_3 = read_u32(object_208 + 0x10) as usize;
                call1(method_3, (this + 0x208) as u32);
                call1(0x800C_9560, (this + 0x70) as u32);
                let object_78 = read_u32(this + 0x78) as usize;
                let method_4 = read_u32(object_78 + 0x10) as usize;
                call1(method_4, (this + 0x70) as u32);
            }
            call1(platform::rel(0x8061_48F0usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80614880` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80614880(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80614890` (`d_basesNP`), 80 bytes.
pub unsafe fn call_80006ea0_80614890(this: usize) -> u32 {
    let field_274 = u32::from(read_u8(this + 0x274));
    if field_274 != 0 {
        let field_275 = u32::from(read_u8(this + 0x275));
        if field_275 != 0 {
            let global = read_u32(0x8042_A204);
            if global == 2 {
                call1(0x8000_6EA0, (this + 0x70) as u32);
            }
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806148E0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806148e0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls `0x800C9500`.
///
/// # Original (untabled)
/// - Address: `0x80614990` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9500_80614990(arg3: u32) -> u32 {
    let result = call1(0x800C_9500, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80614A10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80614a10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80614A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80614a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80614B20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80614b20() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80614B30` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80614b30(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 1, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80614BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80614ba0() {
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x80614BB0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9380_80614bb0(arg3: u32) -> u32 {
    let result = call2(0x800C_9380, arg3.wrapping_add(0x70), 2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80614C40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80614c40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80614D60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80614d60() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80614D70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80614d70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80614D80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80614d80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80614D90` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80614d90(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80614DF0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80614df0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80614E00` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80614e00(this: usize) -> u32 {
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
/// - Address: `0x80614E20` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80614e20(this: usize) -> u32 {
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
/// - Address: `0x80614E40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80614e40(this: usize) -> u32 {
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
/// - Address: `0x80614E60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80614e60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80614E70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80614e70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80614E80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80614e80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80614E90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80614e90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80614EA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80614ea0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80614EB0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80614eb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806153A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806153a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80615430` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80615430() -> u32 {
    let result = call1(0x8016_28C0, 0x2E0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_5460usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80615520` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80615520(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80615670` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80615670(arg3: u32, arg4: u32) {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80615700` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_80615800_80615700(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    let chosen: u32;
    if field_2d8 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_5800usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let field_2d4 = read_u32(this + 0x2D4);
            let global = read_f32(platform::rel(0x807C_6B00usize));
            write_u8(this + 0x80, 8);
            write_u8(this + 0x2D8, 1);
            write_u8(this + 0x2D9, 0);
            write_u8(this + 0x2DB, 0);
            write_u8(this + 0x2DC, 0);
            write_f32(this + 0x29C, global);
            if field_2d4 == 1 {
                write_u32(this + 0x2A4, 3);
            } else {
                if field_2d4 == 2 {
                    write_u32(this + 0x2A4, 4);
                } else {
                    let pointer = read_u32(0x8042_A040) as usize;
                    let field_26 = u32::from(read_u8(pointer + 0x26));
                    write_u32(this + 0x2A4, field_26 as i8 as u32);
                }
            }
            let field_2a4 = read_u32(this + 0x2A4);
            write_u32(this + 0x2A8, 0xFFFF_FFFF);
            let object_268 = read_u32(this + 0x268) as usize;
            write_u32(this + 0x2CC, field_2a4);
            write_u32(this + 0x2D0, 3);
            let field_bb = u32::from(read_u8(object_268 + 0xBB));
            write_u8(object_268 + 0xBB, (field_bb & 0xFE) as u8);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method = read_u32(object_7c + 0x10) as usize;
            call3(method, (this + 0x74) as u32, object_268 as u32, field_2a4);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80615940` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_80615940(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800B_3B50, 0xFFFF_FFFF);
        let chosen_2: u32;
        if result_2 != 0 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(platform::rel(0x8060_0510usize), result_2);
            chosen_2 = result_3.leading_zeros() >> 5;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806159A0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_800c9560_806159a0(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    if field_2d8 != 0 {
        let field_2d9 = u32::from(read_u8(this + 0x2D9));
        if field_2d9 != 0 {
            let object_20c = read_u32(this + 0x20C) as usize;
            let method = read_u32(object_20c + 0x10) as usize;
            call1(method, (this + 0x20C) as u32);
            call1(0x800C_9560, (this + 0x74) as u32);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method_2 = read_u32(object_7c + 0x10) as usize;
            call1(method_2, (this + 0x74) as u32);
            call1(platform::rel(0x8061_5A80usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80615A20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80615a20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80615A30` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80615a30(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    if field_2d8 != 0 {
        let field_2d9 = u32::from(read_u8(this + 0x2D9));
        if field_2d9 != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80615A70` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80615a70(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80616050` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80616050(this: usize) -> u32 {
    let field_2c4 = read_u32(this + 0x2C4);
    if field_2c4 != 0 {
        write_u32(this + 0x2C4, field_2c4.wrapping_sub(1));
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4070u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80616090` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80616090(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 9 fields, starting at `+0xE49`.
///
/// # Original (untabled)
/// - Address: `0x806160A0` (`d_basesNP`), 112 bytes.
pub unsafe fn copy_into_e49_806160a0(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_6C40usize));
    let object_24c = read_u32(this + 0x24C) as usize;
    let global_2 = read_f32(platform::rel(0x807C_6C44usize));
    write_u8(object_24c + 0xE49, 1);
    let object_24c_2 = read_u32(this + 0x24C) as usize;
    write_f32(stack, global);
    let object_ddc = read_u32(object_24c_2 + 0xDDC) as usize;
    write_f32(stack + 4, global_2);
    write_f32(object_ddc + 0x44, global);
    write_f32(object_ddc + 0x48, global_2);
    let object_250 = read_u32(this + 0x250) as usize;
    write_u8(object_250 + 0xE49, 1);
    let object_250_2 = read_u32(this + 0x250) as usize;
    let object_ddc_2 = read_u32(object_250_2 + 0xDDC) as usize;
    write_f32(object_ddc_2 + 0x44, global);
    write_f32(object_ddc_2 + 0x48, global_2);
    let object_254 = read_u32(this + 0x254) as usize;
    write_u8(object_254 + 0xE49, 1);
    let object_254_2 = read_u32(this + 0x254) as usize;
    let object_ddc_3 = read_u32(object_254_2 + 0xDDC) as usize;
    write_f32(object_ddc_3 + 0x44, global);
    write_f32(object_ddc_3 + 0x48, global_2);
    object_ddc_3 as u32
}

/// Writes fixed values, starting at `+0x2A8`.
///
/// # Original (untabled)
/// - Address: `0x80616240` (`d_basesNP`), 40 bytes.
pub unsafe fn reset_2a8_80616240(this: usize) -> u32 {
    let object_24c = read_u32(this + 0x24C) as usize;
    write_u32(this + 0x2A8, 0xFFFF_FFFF);
    write_u8(object_24c + 0xE50, 0);
    let object_250 = read_u32(this + 0x250) as usize;
    write_u8(object_250 + 0xE50, 0);
    let object_254 = read_u32(this + 0x254) as usize;
    write_u8(object_254 + 0xE50, 0);
    object_254 as u32
}

/// Writes fixed values, starting at `+0x2A8`.
///
/// # Original (untabled)
/// - Address: `0x80616370` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2a8_80616370(this: usize) {
    write_u32(this + 0x2A8, 0xFFFF_FFFF);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80616530` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_800b44d0_80616530(this: usize) -> u32 {
    let field_2a4 = read_u32(this + 0x2A4);
    if (field_2a4 as i32) < (3u32 as i32) {
        return this as u32;
    }
    if field_2a4 == 3 {
        let field_294 = read_u32(this + 0x294);
        let result = call3(0x800B_44D0, field_294, 1, 0);
        return result;
    }
    let field_298 = read_u32(this + 0x298);
    let result_2 = call3(0x800B_44D0, field_298, 1, 0);
    result_2
}
