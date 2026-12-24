//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F9670` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8015f9f0_806f9670(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0xA0) != 0 {
            if arg3.wrapping_add(0xA0) != 0 {
                if arg3.wrapping_add(0xB8) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0xB8), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806F96F0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806f96f0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806F9750` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806f9750(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806F9760` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806f9760(this: usize) -> u32 {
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
/// - Address: `0x806F9780` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806f9780(this: usize) -> u32 {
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
/// - Address: `0x806F97A0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806f97a0(this: usize) -> u32 {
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
/// - Address: `0x806F97C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806f97c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806F97D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806f97d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806F97E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806f97e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806F97F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806f97f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806F9800` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806f9800(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806F9810` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806f9810(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806F9820` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806f9820(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806F9830` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806f9830(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F9BA0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806f9ba0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806F9C30` (`d_basesNP`), 216 bytes.
pub unsafe fn create_806f9c30() -> u32 {
    let result = call1(0x8016_28C0, 0x648);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_2958u32));
        write_u32(result.wrapping_add(0x524) as usize, platform::rel(0x8080_2BD8u32));
        write_u32(result.wrapping_add(0x528) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x52C), platform::rel(0x8080_2BD8u32));
        write_u32(result.wrapping_add(0x548) as usize, 0);
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x550));
        call1(0x8016_9CD0, result.wrapping_add(0x590));
        call1(0x8016_8D10, result.wrapping_add(0x5D0));
        write_u32(result.wrapping_add(0x5D0) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x608) as usize, 0);
        write_u32(result.wrapping_add(0x60C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        write_u32(result.wrapping_add(0x614) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x618), 0x8032_95D8);
        write_u32(result.wrapping_add(0x60C) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x634) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806F9D10` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806f9d10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806F9FE0` (`d_basesNP`), 420 bytes.
pub unsafe fn step_through_80064f50_806f9fe0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA030` (`d_basesNP`), 328 bytes.
pub unsafe fn step_through_80064af0_806fa030(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x18, field_ac);
    write_f32(stack + 0x1C, field_b0);
    write_f32(stack + 0x20, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0x10, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0x12, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x14, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x18) as u32, (stack + 0x10) as u32, 1, field_b0, field_ac);
    let result_2 = call1(0x8016_8400, (this + 0x550) as u32);
    write_u32(stack + 0xC, result_2);
    let result_3 = call2(0x8023_B200, (stack + 0xC) as u32, platform::rel(0x8080_2940u32));
    let local_28 = read_f32(stack + 0x20);
    let local_24 = read_f32(stack + 0x1C);
    let local_20 = read_f32(stack + 0x18);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x58) as u32, local_20, local_24, local_28);
    let local_1a = u32::from(read_u16(stack + 0x12));
    write_u16(stack + 8, local_1a as u16);
    call2(0x8016_EDD0, (stack + 0x58) as u32, (stack + 8) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack + 4, local_18 as u16);
    call2(0x8016_ECB0, (stack + 0x58) as u32, (stack + 4) as u32);
    let local_1c = u32::from(read_u16(stack + 0x14));
    write_u16(stack, local_1c as u16);
    call2(0x8016_EEF0, (stack + 0x58) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x550) as u32, (stack + 0x58) as u32);
    call2(0x8016_A150, (this + 0x550) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x550) as u32, 0);
    let chosen: u32;
    if result_3 != 0 {
        let field_c = read_u32(result_3.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8180, (this + 0x550) as u32, chosen, (stack + 0x28) as u32);
    call2(0x8016_A170, (this + 0x590) as u32, (stack + 0x28) as u32);
    call2(0x8016_A150, (this + 0x590) as u32, (this + 0xDC) as u32);
    let result_14 = call2(0x8016_A1A0, (this + 0x590) as u32, 0);
    result_14
}

/// Calls `0x806FA030`.
///
/// # Original (untabled)
/// - Address: `0x806FA180` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806fa030_806fa180(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806F_A030usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA190` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806fa190(this: usize) -> u32 {
    let object_550 = read_u32(this + 0x550) as usize;
    let method = read_u32(object_550 + 0x14) as usize;
    call1(method, (this + 0x550) as u32);
    let object_590 = read_u32(this + 0x590) as usize;
    let method_2 = read_u32(object_590 + 0x14) as usize;
    call1(method_2, (this + 0x590) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA1F0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_800b4db0_806fa1f0(this: usize) -> u32 {
    let result = call1(0x800B_4DB0, this as u32);
    let result_2 = call1(0x8016_A5D0, result);
    let field_540 = read_u32(this + 0x540);
    if field_540 != result_2 {
        let object_5d0 = read_u32(this + 0x5D0) as usize;
        let method_2 = read_u32(object_5d0 + 0x10) as usize;
        call1(method_2, (this + 0x5D0) as u32);
        let object_550 = read_u32(this + 0x550) as usize;
        let method = read_u32(object_550 + 0x10) as usize;
        call1(method, (this + 0x550) as u32);
        let object_590 = read_u32(this + 0x590) as usize;
        let method_3 = read_u32(object_590 + 0x10) as usize;
        call1(method_3, (this + 0x590) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FA3C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fa3c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FA4F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fa4f0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA610` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8023b300_806fa610(_arg3: u32, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8023_B300, arg6);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x8080_2948u32));
    let chosen_2: u32;
    if result_2 == 0 {
        call2(0x8024_18B0, arg5, stack as u32);
        let local_8 = read_f32(stack);
        let global = read_f32(platform::rel(0x807C_C36Cusize));
        let local_c = read_f32(stack + 4);
        let local_10 = read_f32(stack + 8);
        write_f32(stack, (f64::from(local_8) * f64::from(global)) as f32);
        write_f32(stack + 4, (f64::from(local_c) * f64::from(global)) as f32);
        write_f32(stack + 8, (f64::from(local_10) * f64::from(global)) as f32);
        let method_call = platform::guest_fn!(0x8024_1BE0, fn(u32, u32, f32, f32, f32) -> u32);
        let result_4 = method_call(arg5, stack as u32, (f64::from(local_c) * f64::from(global)) as f32, (f64::from(local_8) * f64::from(global)) as f32, global);
        chosen_2 = result_4;
    } else {
        let result_5 = call2(0x8024_1BE0, arg5, result.wrapping_add(0x38));
        chosen_2 = result_5;
    }
    chosen_2
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA6D0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_80166a70_806fa6d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x60C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x5D0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5D0), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x590), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x550), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FA770` (`d_basesNP`), 540 bytes.
pub unsafe fn step_through_80600160_806fa770() -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C370usize));
    let global_2 = read_f32(platform::rel(0x807C_C374usize));
    let global_3 = read_f32(platform::rel(0x807C_C378usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8080_28B4usize), global_4);
    write_f32(stack + 0x48, global);
    write_f32(stack + 0x4C, global_2);
    write_f32(stack + 0x50, global_3);
    write_f32(platform::rel(0x8080_28C0usize), global);
    write_f32(platform::rel(0x8080_28C4usize), global_2);
    write_f32(platform::rel(0x8080_28C8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x806F_A990u32), platform::rel(0x8082_ED68u32), platform::rel(0x8080_28A8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    let global_6 = read_u32(platform::rel(0x8080_2C20usize));
    let global_7 = read_u32(platform::rel(0x8080_2C24usize));
    let global_8 = read_u32(platform::rel(0x8080_2C28usize));
    let global_9 = read_u32(platform::rel(0x8080_2C2Cusize));
    let global_10 = read_u32(platform::rel(0x8080_2C30usize));
    let global_11 = read_u32(platform::rel(0x8080_2C34usize));
    let global_12 = read_u32(platform::rel(0x8080_2C38usize));
    let global_13 = read_u32(platform::rel(0x8080_2C3Cusize));
    let global_14 = read_u32(platform::rel(0x8080_2C40usize));
    write_u32(platform::rel(0x8082_ED74usize), global_5);
    write_u32(stack + 0x24, global_6);
    write_u32(stack + 0x28, global_7);
    write_u32(stack + 0x2C, global_8);
    write_u32(stack + 0x30, global_9);
    write_u32(stack + 0x34, global_10);
    write_u32(stack + 0x38, global_11);
    write_u32(stack + 0x3C, global_12);
    write_u32(stack + 0x40, global_13);
    write_u32(stack + 0x44, global_14);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ED88u32), platform::rel(0x8080_2C68u32), platform::rel(0x8080_2C38u32), global_13, global_12, global_11, global_10, global_9);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_ED88usize), platform::rel(0x8080_2CB0u32));
    write_u32(platform::rel(0x8082_ED94usize), local_44);
    write_u32(platform::rel(0x8082_ED98usize), local_48);
    write_u32(platform::rel(0x8082_ED9Cusize), local_4c);
    write_u32(platform::rel(0x8082_EDA0usize), local_38);
    write_u32(platform::rel(0x8082_EDA4usize), local_3c);
    write_u32(platform::rel(0x8082_EDA8usize), local_40);
    write_u32(platform::rel(0x8082_EDACusize), local_2c);
    write_u32(platform::rel(0x8082_EDB0usize), local_30);
    write_u32(platform::rel(0x8082_EDB4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_ED88u32), platform::rel(0x806F_A9B0u32), platform::rel(0x8082_ED78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_15 = read_u32(platform::rel(0x8080_2C44usize));
    let global_16 = read_u32(platform::rel(0x8080_2C48usize));
    let global_17 = read_u32(platform::rel(0x8080_2C4Cusize));
    let global_18 = read_u32(platform::rel(0x8080_2C50usize));
    let global_19 = read_u32(platform::rel(0x8080_2C54usize));
    let global_20 = read_u32(platform::rel(0x8080_2C58usize));
    let global_21 = read_u32(platform::rel(0x8080_2C5Cusize));
    let global_22 = read_u32(platform::rel(0x8080_2C60usize));
    let global_23 = read_u32(platform::rel(0x8080_2C64usize));
    write_u32(stack, global_15);
    write_u32(stack + 4, global_16);
    write_u32(stack + 8, global_17);
    write_u32(stack + 0xC, global_18);
    write_u32(stack + 0x10, global_19);
    write_u32(stack + 0x14, global_20);
    write_u32(stack + 0x18, global_21);
    write_u32(stack + 0x1C, global_22);
    write_u32(stack + 0x20, global_23);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EDC8u32), platform::rel(0x8080_2C8Cu32), platform::rel(0x8080_2C5Cu32), global_22, global_21, global_20, global_19, global_18);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EDC8usize), platform::rel(0x8080_2CB0u32));
    write_u32(platform::rel(0x8082_EDD4usize), local_20);
    write_u32(platform::rel(0x8082_EDD8usize), local_24);
    write_u32(platform::rel(0x8082_EDDCusize), local_28);
    write_u32(platform::rel(0x8082_EDE0usize), local_14);
    write_u32(platform::rel(0x8082_EDE4usize), local_18);
    write_u32(platform::rel(0x8082_EDE8usize), local_1c);
    write_u32(platform::rel(0x8082_EDECusize), global_15);
    write_u32(platform::rel(0x8082_EDF0usize), local_c);
    write_u32(platform::rel(0x8082_EDF4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x8082_EDC8u32), platform::rel(0x806F_A9B0u32), platform::rel(0x8082_EDB8u32), local_c, global_15, local_1c, local_18, local_14);
    result_5
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806FA990` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806fa990() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8080_28A8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FAA10` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806faa10(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806FAAA0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806faaa0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FAC30` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_806fb3e0_806fac30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_C3B0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x734, field_b4);
    write_u32(this + 0x8AC, 0);
    write_f32(this + 0x72C, fsubs(f64::from(field_ac), f64::from(global)));
    write_f32(this + 0x730, fadds(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(platform::rel(0x806F_B3E0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, fsubs(f64::from(field_ac), f64::from(global)), field_b4, field_b0);
    let global_2 = read_f32(platform::rel(0x807C_C3B4usize));
    let global_3 = read_f32(platform::rel(0x807C_C3B8usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xB4, global_3);
    write_u8(this + 0x8C8, 0xFF);
    write_u8(this + 0x8C4, 0);
    write_u8(this + 0x8C9, 0xFF);
    write_u8(this + 0x8C5, 0);
    write_u8(this + 0x8CA, 0xFF);
    write_u8(this + 0x8C6, 0);
    write_u8(this + 0x8CB, 0xFF);
    write_u8(this + 0x8C7, 0);
    write_u16(this + 0x8BA, 0);
    write_u16(this + 0x8B6, 0);
    write_u8(this + 0x8FC, 0);
    write_u8(this + 0x8FD, 0);
    write_u8(this + 0x8FE, 0);
    write_u8(this + 0x8FF, 0);
    write_u32(this + 0x900, 0xFFFF_FFFF);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32) -> u32);
    method_call((this + 0x148) as u32, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x8082_EE08u32));
    let global_4 = read_f32(platform::rel(0x807C_C3B8usize));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_4);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806FADA0` (`d_basesNP`), 160 bytes.
pub unsafe fn call_slot_10_806fada0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    write_u8(this + 0x8C8, 0xFF);
    write_u8(this + 0x8C9, 0xFF);
    write_u8(this + 0x8CA, 0xFF);
    write_u8(this + 0x8CB, 0xFF);
    write_u32(this + 0x6A4, 0);
    write_u32(this + 0x6A8, 0);
    write_u32(this + 0x6AC, 0);
    write_u32(this + 0x6B0, 0);
    write_u32(this + 0x6B4, 0);
    write_u32(this + 0x6B8, 0);
    write_u32(this + 0x6BC, 0);
    write_u32(this + 0x6C0, 0);
    write_u32(this + 0x6C4, 0);
    write_u32(this + 0x6C8, 0);
    write_u32(this + 0x6CC, 0);
    write_u32(this + 0x6D0, 0);
    write_u32(this + 0x6D4, 0);
    write_u32(this + 0x6D8, 0);
    write_u32(this + 0x6DC, 0);
    write_u32(this + 0x6E0, 0);
    write_u32(this + 0x6E4, 0);
    write_u16(this + 0x8B6, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FAF00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806faf00() -> u32 {
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FAF10` (`d_basesNP`), 532 bytes.
pub unsafe fn step_through_8008c590_806faf10(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let field_8fc = u32::from(read_u8(object_4 + 0x8FC));
    let chosen: u32;
    if field_8fc == 0 {
        let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
        if field_38c != 1 {
            return this as u32;
        }
        let result = call2(0x8008_C590, this as u32, (object_4_2 + 0x148) as u32);
        if result != 0 {
            let object_60 = read_u32(object_4_2 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_2 = call1(method, object_4_2 as u32);
            let field_0 = u32::from(read_u8(result_2 as usize));
            write_u8((((object_4 as u32).wrapping_add(field_0 as i8 as u32)).wrapping_add(0x8C8)) as usize, field_0 as u8);
            let field_8ba = u32::from(read_u16(object_4 + 0x8BA));
            if field_8ba != 0 {
                return (object_4 as u32).wrapping_add(field_0 as i8 as u32);
            }
            let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
            let pointer = read_u32(platform::rel(0x8082_F078usize)) as usize;
            let method_2 = read_u32(object_60_2 + 0x6C) as usize;
            let field_208 = read_u32(pointer + 0x208);
            let result_3 = call2(method_2, object_4_2 as u32, pointer as u32);
            let field_0_2 = u32::from(read_u8(result_3 as usize));
            if (field_0_2 as i8 as u32) == field_208 {
                let result_4 = call1(0x8013_3640, object_4_2 as u32);
                if result_4 == 0 {
                    return result_4;
                }
                let field_1035 = u32::from(read_u8(object_4_2 + 0x1035));
                let field_ac = read_f32(object_4_2 + 0xAC);
                let field_ac_2 = read_f32(object_4 + 0xAC);
                if field_1035 == 2 {
                    let global = read_f32(platform::rel(0x807C_C3B8usize));
                    if fsubs(f64::from(field_ac), f64::from(field_ac_2)) >= global {
                        write_u16(object_4 + 0x8B8, 1);
                        write_u16(object_4 + 0x8BA, 1);
                        let method_call = platform::guest_fn!(0x8004_4AC0, fn(u32, f32) -> u32);
                        let result_5 = method_call(1, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
                        return result_5;
                    }
                    write_u16(object_4 + 0x8B8, 0);
                } else {
                    let global_2 = read_f32(platform::rel(0x807C_C3B8usize));
                    if fsubs(f64::from(field_ac), f64::from(field_ac_2)) >= global_2 {
                        write_u16(object_4 + 0x8B8, 0);
                    } else {
                        write_u16(object_4 + 0x8B8, 1);
                    }
                }
                write_u16(object_4 + 0x8BA, 1);
                let method_call = platform::guest_fn!(0x8004_4AC0, fn(u32, f32) -> u32);
                let result_6 = method_call(1, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
                return result_6;
            }
            let result_7 = call2(0x8005_6CF0, object_4_2 as u32, 0x49);
            return result_7;
        }
        let field_38c_2 = u32::from(read_u8(object_4_2 + 0x38C));
        if field_38c_2 != 3 {
            return result;
        }
        let result_8 = call2(0x8008_C590, this as u32, arg4 as u32);
        if result_8 == 0 {
            return result_8;
        }
        let field_8 = u32::from(read_u16(object_4_2 + 8));
        if field_8 != 0x8D {
            if field_8.wrapping_add(0xFF56) & 0xFFFF > 1 {
                return field_8.wrapping_add(0x0001_0000);
            }
        }
        let field_8b6 = u32::from(read_u16(object_4 + 0x8B6));
        let field_0_3 = read_u32(object_4_2);
        write_u32((((object_4 as u32).wrapping_add(field_8b6 << 2)).wrapping_add(0x6A4)) as usize, field_0_3);
        let field_8b6_2 = u32::from(read_u16(object_4 + 0x8B6));
        write_u16(object_4 + 0x8B6, field_8b6_2.wrapping_add(1) as u16);
        if field_8b6_2.wrapping_add(1) & 0xFFFF < 0x11 {
            return field_8b6_2;
        }
        write_u16(object_4 + 0x8B6, 0);
        chosen = field_8b6_2;
    } else {
        let field_38c_3 = u32::from(read_u8(object_4_2 + 0x38C));
        let chosen_2: u32;
        if field_38c_3 == 1 {
            let result_9 = call2(0x8008_C590, this as u32, (object_4_2 + 0x148) as u32);
            let chosen_3: u32;
            if result_9 != 0 {
                let result_10 = call2(0x8005_6CF0, object_4_2 as u32, 0x49);
                chosen_3 = result_10;
            } else {
                chosen_3 = result_9;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FB3D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806fb3d0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x8BA`.
///
/// # Original (untabled)
/// - Address: `0x806FB970` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_8ba_806fb970(this: usize) {
    write_u16(this + 0x8BA, 0);
    write_u8(this + 0x8C4, 0);
    write_u8(this + 0x8C5, 0);
    write_u8(this + 0x8C6, 0);
    write_u8(this + 0x8C7, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FB990` (`d_basesNP`), 64 bytes.
pub unsafe fn do_nothing_806fb990() {
}

/// Calls `0x806FB200`.
///
/// # Original (untabled)
/// - Address: `0x806FB9A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_806fb200_806fb9a0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let global = read_u32(platform::rel(0x8082_F078usize));
    let field_900 = read_u32(this + 0x900);
    let field_8fe = u32::from(read_u8(this + 0x8FE));
    write_u8(((global.wrapping_add(field_4 & 0xFF)).wrapping_add(0x6A3)) as usize, field_8fe as u8);
    write_u32(((global.wrapping_add(field_4.rotate_left(2) & 0x3FC)).wrapping_add(0x6B8)) as usize, field_900);
    let result = call5(platform::rel(0x806F_B200usize), this as u32, global.wrapping_add(field_4.rotate_left(2) & 0x3FC), field_8fe, field_900, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FBA80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fba80() {
}

/// Writes fixed values, starting at `+0x8B4`.
///
/// # Original (untabled)
/// - Address: `0x806FC000` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_8b4_806fc000(this: usize) {
    write_u16(this + 0x8B4, 0);
    write_u32(this + 0x8B0, 0);
    write_u8(this + 0x8BC, 0);
    write_u8(this + 0x8BD, 0);
    write_u8(this + 0x8BE, 0);
    write_u8(this + 0x8BF, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FC180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fc180() {
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x806FC190` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_360_806fc190(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FC260` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fc260() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FC270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fc270() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FC280` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fc280() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FC290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fc290() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FC440` (`d_basesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_806fc440() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_3110usize));
    let global_2 = read_u32(platform::rel(0x8080_3114usize));
    let global_3 = read_u32(platform::rel(0x8080_3118usize));
    let global_4 = read_u32(platform::rel(0x8080_311Cusize));
    let global_5 = read_u32(platform::rel(0x8080_3120usize));
    let global_6 = read_u32(platform::rel(0x8080_3124usize));
    let global_7 = read_u32(platform::rel(0x8080_3128usize));
    let global_8 = read_u32(platform::rel(0x8080_312Cusize));
    let global_9 = read_u32(platform::rel(0x8080_3130usize));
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
    method_call(platform::rel(0x8082_EE08u32), platform::rel(0x8080_31C4u32), platform::rel(0x8080_3128u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_EE08usize), platform::rel(0x8080_329Cu32));
    write_u32(platform::rel(0x8082_EE14usize), local_b0);
    write_u32(platform::rel(0x8082_EE18usize), local_b4);
    write_u32(platform::rel(0x8082_EE1Cusize), local_b8);
    write_u32(platform::rel(0x8082_EE20usize), local_a4);
    write_u32(platform::rel(0x8082_EE24usize), local_a8);
    write_u32(platform::rel(0x8082_EE28usize), local_ac);
    write_u32(platform::rel(0x8082_EE2Cusize), local_98);
    write_u32(platform::rel(0x8082_EE30usize), local_9c);
    write_u32(platform::rel(0x8082_EE34usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EE08u32), platform::rel(0x806F_C840u32), platform::rel(0x8082_EDF8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x8080_3134usize));
    let global_11 = read_u32(platform::rel(0x8080_3138usize));
    let global_12 = read_u32(platform::rel(0x8080_313Cusize));
    let global_13 = read_u32(platform::rel(0x8080_3140usize));
    let global_14 = read_u32(platform::rel(0x8080_3144usize));
    let global_15 = read_u32(platform::rel(0x8080_3148usize));
    let global_16 = read_u32(platform::rel(0x8080_314Cusize));
    let global_17 = read_u32(platform::rel(0x8080_3150usize));
    let global_18 = read_u32(platform::rel(0x8080_3154usize));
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
    method_call(platform::rel(0x8082_EE48u32), platform::rel(0x8080_31F0u32), platform::rel(0x8080_314Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_EE48usize), platform::rel(0x8080_329Cu32));
    write_u32(platform::rel(0x8082_EE54usize), local_8c);
    write_u32(platform::rel(0x8082_EE58usize), local_90);
    write_u32(platform::rel(0x8082_EE5Cusize), local_94);
    write_u32(platform::rel(0x8082_EE60usize), local_80);
    write_u32(platform::rel(0x8082_EE64usize), local_84);
    write_u32(platform::rel(0x8082_EE68usize), local_88);
    write_u32(platform::rel(0x8082_EE6Cusize), local_74);
    write_u32(platform::rel(0x8082_EE70usize), local_78);
    write_u32(platform::rel(0x8082_EE74usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EE48u32), platform::rel(0x806F_C840u32), platform::rel(0x8082_EE38u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x8080_3158usize));
    let global_20 = read_u32(platform::rel(0x8080_315Cusize));
    let global_21 = read_u32(platform::rel(0x8080_3160usize));
    let global_22 = read_u32(platform::rel(0x8080_3164usize));
    let global_23 = read_u32(platform::rel(0x8080_3168usize));
    let global_24 = read_u32(platform::rel(0x8080_316Cusize));
    let global_25 = read_u32(platform::rel(0x8080_3170usize));
    let global_26 = read_u32(platform::rel(0x8080_3174usize));
    let global_27 = read_u32(platform::rel(0x8080_3178usize));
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
    method_call(platform::rel(0x8082_EE88u32), platform::rel(0x8080_3218u32), platform::rel(0x8080_3170u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_EE88usize), platform::rel(0x8080_329Cu32));
    write_u32(platform::rel(0x8082_EE94usize), local_68);
    write_u32(platform::rel(0x8082_EE98usize), local_6c);
    write_u32(platform::rel(0x8082_EE9Cusize), local_70);
    write_u32(platform::rel(0x8082_EEA0usize), local_5c);
    write_u32(platform::rel(0x8082_EEA4usize), local_60);
    write_u32(platform::rel(0x8082_EEA8usize), local_64);
    write_u32(platform::rel(0x8082_EEACusize), local_50);
    write_u32(platform::rel(0x8082_EEB0usize), local_54);
    write_u32(platform::rel(0x8082_EEB4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EE88u32), platform::rel(0x806F_C840u32), platform::rel(0x8082_EE78u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x8080_317Cusize));
    let global_29 = read_u32(platform::rel(0x8080_3180usize));
    let global_30 = read_u32(platform::rel(0x8080_3184usize));
    let global_31 = read_u32(platform::rel(0x8080_3188usize));
    let global_32 = read_u32(platform::rel(0x8080_318Cusize));
    let global_33 = read_u32(platform::rel(0x8080_3190usize));
    let global_34 = read_u32(platform::rel(0x8080_3194usize));
    let global_35 = read_u32(platform::rel(0x8080_3198usize));
    let global_36 = read_u32(platform::rel(0x8080_319Cusize));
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
    method_call(platform::rel(0x8082_EEC8u32), platform::rel(0x8080_3240u32), platform::rel(0x8080_3194u32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_EEC8usize), platform::rel(0x8080_329Cu32));
    write_u32(platform::rel(0x8082_EED4usize), local_44);
    write_u32(platform::rel(0x8082_EED8usize), local_48);
    write_u32(platform::rel(0x8082_EEDCusize), local_4c);
    write_u32(platform::rel(0x8082_EEE0usize), local_38);
    write_u32(platform::rel(0x8082_EEE4usize), local_3c);
    write_u32(platform::rel(0x8082_EEE8usize), local_40);
    write_u32(platform::rel(0x8082_EEECusize), local_2c);
    write_u32(platform::rel(0x8082_EEF0usize), local_30);
    write_u32(platform::rel(0x8082_EEF4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_EEC8u32), platform::rel(0x806F_C840u32), platform::rel(0x8082_EEB8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x8080_31A0usize));
    let global_38 = read_u32(platform::rel(0x8080_31A4usize));
    let global_39 = read_u32(platform::rel(0x8080_31A8usize));
    let global_40 = read_u32(platform::rel(0x8080_31ACusize));
    let global_41 = read_u32(platform::rel(0x8080_31B0usize));
    let global_42 = read_u32(platform::rel(0x8080_31B4usize));
    let global_43 = read_u32(platform::rel(0x8080_31B8usize));
    let global_44 = read_u32(platform::rel(0x8080_31BCusize));
    let global_45 = read_u32(platform::rel(0x8080_31C0usize));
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
    method_call(platform::rel(0x8082_EF08u32), platform::rel(0x8080_326Cu32), platform::rel(0x8080_31B8u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_EF08usize), platform::rel(0x8080_329Cu32));
    write_u32(platform::rel(0x8082_EF14usize), local_20);
    write_u32(platform::rel(0x8082_EF18usize), local_24);
    write_u32(platform::rel(0x8082_EF1Cusize), local_28);
    write_u32(platform::rel(0x8082_EF20usize), local_14);
    write_u32(platform::rel(0x8082_EF24usize), local_18);
    write_u32(platform::rel(0x8082_EF28usize), local_1c);
    write_u32(platform::rel(0x8082_EF2Cusize), global_37);
    write_u32(platform::rel(0x8082_EF30usize), local_c);
    write_u32(platform::rel(0x8082_EF34usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8082_EF08u32), platform::rel(0x806F_C840u32), platform::rel(0x8082_EEF8u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FC8A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806fc8a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806FC930` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806fc930(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FCA80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806fca80() -> u32 {
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806FCA90` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80162510_806fca90() -> u32 {
    let global = read_u32(platform::rel(0x8082_F078usize));
    if global != 0 {
        call1(0x8016_2510, global);
        write_u32(platform::rel(0x8082_F078usize), 0);
    }
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806FCC30` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_0_806fcc30(this: usize) {
    write_u32(this, 0xFFFF_FFFF);
    write_u32(this + 4, 9);
    write_u8(this + 8, 0);
    write_u8(this + 9, 0);
    write_u32(this + 0xC, 0);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806FCD10` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_806fcd10(arg3: u32, arg4: u32) {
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
/// - Address: `0x806FCF00` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806fcf00(arg3: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806FCF40` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806fcf40(this: usize) -> u32 {
    let object_194 = read_u32(this + 0x194) as usize;
    let method = read_u32(object_194 + 0x10) as usize;
    call1(method, (this + 0x194) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806FCF70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806fcf70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806FDCF0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806fdcf0(this: usize) -> u32 {
    let field_700 = read_u32(this + 0x700);
    if field_700 != 0x12 {
        return this as u32;
    }
    let object_194 = read_u32(this + 0x194) as usize;
    let method = read_u32(object_194 + 0x18) as usize;
    let result = call2(method, (this + 0x194) as u32, platform::rel(0x8082_EF48u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806FDD20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806fdd20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FDD30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fdd30() {
}

/// Writes fixed values, starting at `+0x214`.
///
/// # Original (untabled)
/// - Address: `0x806FDD40` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_214_806fdd40(this: usize) {
    write_u32(this + 0x214, 0);
    write_u32(this + 0x21C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FDF70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fdf70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FE160` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fe160() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FE800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fe800() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FEA20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806fea20() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FEA30` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806fea30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FEA90` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_802d7b20_806fea90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x58C) as u32) != 0 {
            call2(0x802D_7B20, (this + 0x58C) as u32, 0);
        }
        if ((this + 0x464) as u32) != 0 {
            if ((this + 0x464) as u32) != 0 {
                write_u32(this + 0x464, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x464) as u32, 0x8032_9958);
                if ((this + 0x464) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x464) as u32, 0);
                }
            }
        }
        if ((this + 0x34C) as u32) != 0 {
            call2(0x802D_7B20, (this + 0x34C) as u32, 0);
        }
        if ((this + 0x224) as u32) != 0 {
            if ((this + 0x224) as u32) != 0 {
                write_u32(this + 0x224, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x224) as u32, 0x8032_9958);
                if ((this + 0x224) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x224) as u32, 0);
                }
            }
        }
        if ((this + 0x194) as u32) != 0 {
            if ((this + 0x194) as u32) != 0 {
                if ((this + 0x1AC) as u32) != 0 {
                    call2(0x8015_F9F0, (this + 0x1AC) as u32, 0);
                }
            }
        }
        call4(0x802D_CA98, (this + 0x74) as u32, platform::rel(0x806F_CC60u32), 0x10, 0x12);
        call2(0x8006_C490, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806FEC10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806fec10(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806FEC20` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806fec20(this: usize) -> u32 {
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
/// - Address: `0x806FEC40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806fec40(this: usize) -> u32 {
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
/// - Address: `0x806FEC60` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806fec60(this: usize) -> u32 {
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
/// - Address: `0x806FEC80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806fec80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806FEC90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806fec90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806FECA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806feca0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806FECB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806fecb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806FECC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806fecc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806FECD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806fecd0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806FECE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806fece0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806FECF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806fecf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF1E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806ff1e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806FF270` (`d_basesNP`), 76 bytes.
pub unsafe fn create_806ff270() -> u32 {
    let result = call1(0x8016_28C0, 0x3A8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_3744u32));
    }
    result
}

/// Stores 9 fields, starting at `+0x320`.
///
/// # Original (untabled)
/// - Address: `0x806FF2C0` (`d_basesNP`), 84 bytes.
pub unsafe fn copy_into_320_806ff2c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_C478usize));
    let global_2 = read_f32(platform::rel(0x807C_C47Cusize));
    let global_3 = read_f32(0x8042_BB08);
    let global_4 = read_f32(0x8042_BB0C);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global);
    write_f32(this + 0x31C, global);
    write_f32(this + 0x328, global_3);
    write_f32(this + 0x32C, global_4);
    write_u32(this + 0x39C, 0);
    write_u32(this + 0x394, 0xB4);
    write_u32(this + 0x398, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF320` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_806ff390_806ff320(arg3: u32) -> u32 {
    call1(platform::rel(0x806F_F390usize), arg3);
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FF360` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ff360() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FF370` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ff370() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FF380` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ff380() -> u32 {
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806FF450` (`d_basesNP`), 108 bytes.
pub unsafe fn create_806ff450() -> u32 {
    let result = call1(0x8016_28C0, 0x4A8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_3848u32));
        call2(0x8006_9020, result.wrapping_add(0x394), platform::rel(0x8080_3848u32));
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call1(0x8007_F7A0, result.wrapping_add(0x3C0));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF570` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_806ff4c0_806ff570(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_C480usize));
    let global_2 = read_f32(platform::rel(0x807C_C484usize));
    let global_3 = read_f32(platform::rel(0x807C_C488usize));
    let global_4 = read_f32(platform::rel(0x807C_C48Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x806F_F4C0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, global_3, global_2, global);
    let global_5 = read_f32(platform::rel(0x807C_C490usize));
    let global_6 = read_f32(platform::rel(0x807C_C494usize));
    let global_7 = read_f32(platform::rel(0x807C_C498usize));
    let global_8 = read_f32(platform::rel(0x807C_C49Cusize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3C0) as u32, this as u32, 0, 0, 0, 3, 0, 0, global_5, global_6, global_7, global_8);
    write_u32(this + 0x48C, 4);
    call1(0x8007_F900, (this + 0x3C0) as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3B4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3B4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3B4) as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF660` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_806ff660(arg3: u32) -> u32 {
    let result = call2(0x8006_4F50, arg3, 0);
    if result == 0 {
        call1(0x8007_FDA0, arg3.wrapping_add(0x3C0));
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF6B0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a0f0_806ff6b0(this: usize) -> u32 {
    call3(0x8016_A0F0, (this + 0x3B4) as u32, 2, 1);
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF730` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_806ff730(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x3C0), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806FF800` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_806ff800(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FF830` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ff830() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FF840` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ff840() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806FF850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ff850() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806FF860` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ff860() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF870` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_806ff870(arg3: u32, arg4: u32) {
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
/// - Address: `0x806FF8D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806ff8d0() -> u32 {
    let result = call1(0x8016_28C0, 0x3990);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x806F_FB50usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FF910` (`d_basesNP`), 564 bytes.
pub unsafe fn step_through_80056cf0_806ff910(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call2(0x8005_6CF0, object_4 as u32, 0x4F);
        if result != 0 {
            return result;
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let field_4 = read_u32(this + 4);
        let method_2 = read_u32(object_60 + 0x3F4) as usize;
        let result_2 = call3(method_2, object_4 as u32, field_4, 9);
        chosen = result_2;
    } else {
        let field_8 = u32::from(read_u16(object_4 + 8));
        if field_8 == 0x12B {
            let object_394 = read_u32(object_4 + 0x394) as usize;
            let method_9 = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method_9, (object_4 + 0x394) as u32);
            let vtable = read_u32(result_3 as usize) as usize;
            let method_11 = read_u32(vtable + 0x14) as usize;
            let result_4 = call2(method_11, result_3, platform::rel(0x8082_BA08u32));
            if result_4 == 0 {
                let object_394_2 = read_u32(object_4 + 0x394) as usize;
                let method_10 = read_u32(object_394_2 + 0x28) as usize;
                let result_5 = call1(method_10, (object_4 + 0x394) as u32);
                let vtable_2 = read_u32(result_5 as usize) as usize;
                let method_12 = read_u32(vtable_2 + 0x14) as usize;
                let result_6 = call2(method_12, result_5, platform::rel(0x8082_B984u32));
                if result_6 == 0 {
                    let object_394_3 = read_u32(object_4 + 0x394) as usize;
                    let method_3 = read_u32(object_394_3 + 0x28) as usize;
                    let result_7 = call1(method_3, (object_4 + 0x394) as u32);
                    let vtable_3 = read_u32(result_7 as usize) as usize;
                    let method_4 = read_u32(vtable_3 + 0x14) as usize;
                    let result_8 = call2(method_4, result_7, platform::rel(0x8082_B9C4u32));
                    let chosen_2: u32;
                    if result_8 != 0 {
                        let object_738 = read_u32(object_4 + 0x738) as usize;
                        let field_4_2 = read_u32(this + 4);
                        let object_60_2 = read_u32(object_738 + 0x60) as usize;
                        let method_8 = read_u32(object_60_2 + 0x3F4) as usize;
                        let result_9 = call3(method_8, object_738 as u32, field_4_2, 9);
                        if result_9 != 0 {
                            let field_348 = u32::from(read_u8(object_4_2 + 0x348));
                            let result_10 = call2(platform::rel(0x806A_3570usize), object_4 as u32, field_348);
                            return result_10;
                        }
                        chosen_2 = result_9;
                    } else {
                        chosen_2 = result_8;
                    }
                    return chosen_2;
                }
            }
            let object_348 = u32::from(read_u8(object_4_2 + 0x348));
            let object_60_3 = read_u32(object_4_2 + 0x60) as usize;
            let method = read_u32(object_60_3 + 0x280) as usize;
            let result_11 = call1(method, object_4_2 as u32);
            let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
            write_u32(stack, 0x4330_0000);
            let object_60_4 = read_u32(object_4 + 0x60) as usize;
            let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C4B8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C4B8usize) + 4)));
            let method_7 = read_u32(object_60_4 + 0x2F4) as usize;
            write_u32(stack + 4, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_11)) ^ 0x8000_0000);
            let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
            let method_call = platform::guest_fn!(method_7, fn(u32, u32, u32, f32) -> u32);
            let result_12 = method_call(object_4 as u32, platform::rel(0x807D_0000u32), field_7fbd3e60, fsubs(local_8, global));
            return result_12;
        }
        let chosen_3: u32;
        if field_8 == 0x129 {
            let object_394_4 = read_u32(object_4 + 0x394) as usize;
            let method_5 = read_u32(object_394_4 + 0x28) as usize;
            let result_13 = call1(method_5, (object_4 + 0x394) as u32);
            let vtable_4 = read_u32(result_13 as usize) as usize;
            let method_6 = read_u32(vtable_4 + 0x18) as usize;
            let result_14 = call2(method_6, result_13, platform::rel(0x8082_B66Cu32));
            let chosen_4: u32;
            if result_14 != 0 {
                let field_348_2 = u32::from(read_u8(object_4_2 + 0x348));
                let result_15 = call2(platform::rel(0x8069_A940usize), object_4 as u32, field_348_2);
                chosen_4 = result_15;
            } else {
                chosen_4 = result_14;
            }
            chosen_3 = chosen_4;
        } else {
            chosen_3 = this as u32;
        }
        chosen = chosen_3;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806FFB20` (`d_basesNP`), 36 bytes.
pub unsafe fn get_0_806ffb20() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C4A4usize));
    write_u32(stack + 4, fctiwz(global));
    let local_c = read_u32(stack + 4);
    local_c
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FFD30` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_806ffd30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x290) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x294) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_F08Cu32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x1C) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FFEC0` (`d_basesNP`), 296 bytes.
pub unsafe fn step_through_8008c3e0_806ffec0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C4C0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x8F0, field_ac);
    let global_2 = read_f32(platform::rel(0x807C_C4C4usize));
    write_f32(this + 0x8F4, field_b0);
    let global_3 = read_f32(platform::rel(0x807C_C4C8usize));
    write_f32(this + 0x8F8, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(platform::rel(0x8080_3A24usize), global_2);
    write_f32(platform::rel(0x8080_3A28usize), global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x8080_3A1Cu32), global_2, global, field_b4);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u8(this + 0x1E8, field_38f as u8);
    write_u8(this + 0x1E6, 0);
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, (field_4 & 1) as u8);
    let chosen: u32;
    if field_4 & 1 == 1 {
        chosen = 0x4000;
    } else {
        chosen = 0xFFFF_C000;
    }
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack, 0x4330_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C4B8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C4B8usize) + 4)));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = read_f32(platform::rel(0x807C_C4CCusize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_6 = read_f32(platform::rel(0x807C_C4C4usize));
    let field_ac_2 = read_f32(this + 0xAC);
    write_u16(this + 0x104, chosen as u16);
    write_f32(this + 0xAC, fsubs(f64::from(field_ac_2), f64::from((f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32)) as f32)));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_F08Cu32), field_7fbd3e60, chosen, (f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32)) as f32, (f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32, fsubs(local_8, global_4));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806FFFF0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806ffff0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x298) as usize;
    call1(method_2, this as u32);
    1
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80700220` (`d_basesNP`), 52 bytes.
pub unsafe fn call_8008c380_80700220(this: usize) -> u32 {
    let field_1ea = u32::from(read_u8(this + 0x1EA));
    if field_1ea != 0 {
        call1(0x8008_C380, (this + 0x148) as u32);
    }
    1
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80700260` (`d_basesNP`), 24 bytes.
pub unsafe fn call_8008c380_80700260(this: usize) -> u32 {
    let field_1ea = u32::from(read_u8(this + 0x1EA));
    if field_1ea == 0 {
        return this as u32;
    }
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80700280` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80700280() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80700290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80700290() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807002A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807002a0() {
}

/// Stores 2 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x807002B0` (`d_basesNP`), 96 bytes.
pub unsafe fn copy_into_ec_807002b0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let object_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack, 0x4330_0000);
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x807C_C4DCusize));
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C4B8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C4B8usize) + 4)));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xEC, global);
    let global_3 = read_f32(platform::rel(0x807C_C4A8usize));
    write_f32(this + 0xE8, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32);
    global_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80700310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80700310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807005B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807005b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807008D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807008d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807008E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807008e0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807008F0` (`d_basesNP`), 852 bytes.
pub unsafe fn step_through_806ff900_807008f0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_3D5Cusize));
    let global_2 = read_u32(platform::rel(0x8080_3D60usize));
    let global_3 = read_u32(platform::rel(0x8080_3D64usize));
    let global_4 = read_u32(platform::rel(0x8080_3D68usize));
    let global_5 = read_u32(platform::rel(0x8080_3D6Cusize));
    let global_6 = read_u32(platform::rel(0x8080_3D70usize));
    let global_7 = read_u32(platform::rel(0x8080_3D74usize));
    let global_8 = read_u32(platform::rel(0x8080_3D78usize));
    let global_9 = read_u32(platform::rel(0x8080_3D7Cusize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806F_F900usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8080_3D74u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_F08Cu32), platform::rel(0x8080_3DF0u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_F098usize), local_8c);
    write_u32(platform::rel(0x8082_F09Cusize), local_90);
    write_u32(platform::rel(0x8082_F0A0usize), local_94);
    write_u32(platform::rel(0x8082_F0A4usize), local_80);
    write_u32(platform::rel(0x8082_F0A8usize), local_84);
    write_u32(platform::rel(0x8082_F0ACusize), local_88);
    write_u32(platform::rel(0x8082_F0B0usize), local_74);
    write_u32(platform::rel(0x8082_F0B4usize), local_78);
    write_u32(platform::rel(0x8082_F0B8usize), local_7c);
    write_u32(platform::rel(0x8082_F08Cusize), platform::rel(0x8080_3E8Cu32));
    write_u32(platform::rel(0x8082_F0BCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F08Cu32), platform::rel(0x8070_0CB0u32), platform::rel(0x8082_F080u32), platform::rel(0x8080_3E8Cu32), local_78, local_74, local_88, local_84);
    let global_10 = read_u32(platform::rel(0x8080_3D80usize));
    let global_11 = read_u32(platform::rel(0x8080_3D84usize));
    let global_12 = read_u32(platform::rel(0x8080_3D88usize));
    let global_13 = read_u32(platform::rel(0x8080_3D8Cusize));
    let global_14 = read_u32(platform::rel(0x8080_3D90usize));
    let global_15 = read_u32(platform::rel(0x8080_3D94usize));
    let global_16 = read_u32(platform::rel(0x8080_3D98usize));
    let global_17 = read_u32(platform::rel(0x8080_3D9Cusize));
    let global_18 = read_u32(platform::rel(0x8080_3DA0usize));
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
    method_call(platform::rel(0x8082_F0D0u32), platform::rel(0x8080_3E18u32), platform::rel(0x8080_3D98u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_F0D0usize), platform::rel(0x8080_3EC0u32));
    write_u32(platform::rel(0x8082_F0DCusize), local_68);
    write_u32(platform::rel(0x8082_F0E0usize), local_6c);
    write_u32(platform::rel(0x8082_F0E4usize), local_70);
    write_u32(platform::rel(0x8082_F0E8usize), local_5c);
    write_u32(platform::rel(0x8082_F0ECusize), local_60);
    write_u32(platform::rel(0x8082_F0F0usize), local_64);
    write_u32(platform::rel(0x8082_F0F4usize), local_50);
    write_u32(platform::rel(0x8082_F0F8usize), local_54);
    write_u32(platform::rel(0x8082_F0FCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F0D0u32), platform::rel(0x8070_0C50u32), platform::rel(0x8082_F0C0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_3DA4usize));
    let global_20 = read_u32(platform::rel(0x8080_3DA8usize));
    let global_21 = read_u32(platform::rel(0x8080_3DACusize));
    let global_22 = read_u32(platform::rel(0x8080_3DB0usize));
    let global_23 = read_u32(platform::rel(0x8080_3DB4usize));
    let global_24 = read_u32(platform::rel(0x8080_3DB8usize));
    let global_25 = read_u32(platform::rel(0x8080_3DBCusize));
    let global_26 = read_u32(platform::rel(0x8080_3DC0usize));
    let global_27 = read_u32(platform::rel(0x8080_3DC4usize));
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
    method_call(platform::rel(0x8082_F110u32), platform::rel(0x8080_3E44u32), platform::rel(0x8080_3DBCu32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F110usize), platform::rel(0x8080_3EC0u32));
    write_u32(platform::rel(0x8082_F11Cusize), local_44);
    write_u32(platform::rel(0x8082_F120usize), local_48);
    write_u32(platform::rel(0x8082_F124usize), local_4c);
    write_u32(platform::rel(0x8082_F128usize), local_38);
    write_u32(platform::rel(0x8082_F12Cusize), local_3c);
    write_u32(platform::rel(0x8082_F130usize), local_40);
    write_u32(platform::rel(0x8082_F134usize), local_2c);
    write_u32(platform::rel(0x8082_F138usize), local_30);
    write_u32(platform::rel(0x8082_F13Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F110u32), platform::rel(0x8070_0C50u32), platform::rel(0x8082_F100u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_3DC8usize));
    let global_29 = read_u32(platform::rel(0x8080_3DCCusize));
    let global_30 = read_u32(platform::rel(0x8080_3DD0usize));
    let global_31 = read_u32(platform::rel(0x8080_3DD4usize));
    let global_32 = read_u32(platform::rel(0x8080_3DD8usize));
    let global_33 = read_u32(platform::rel(0x8080_3DDCusize));
    let global_34 = read_u32(platform::rel(0x8080_3DE0usize));
    let global_35 = read_u32(platform::rel(0x8080_3DE4usize));
    let global_36 = read_u32(platform::rel(0x8080_3DE8usize));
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
    method_call(platform::rel(0x8082_F150u32), platform::rel(0x8080_3E68u32), platform::rel(0x8080_3DE0u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F150usize), platform::rel(0x8080_3EC0u32));
    write_u32(platform::rel(0x8082_F15Cusize), local_20);
    write_u32(platform::rel(0x8082_F160usize), local_24);
    write_u32(platform::rel(0x8082_F164usize), local_28);
    write_u32(platform::rel(0x8082_F168usize), local_14);
    write_u32(platform::rel(0x8082_F16Cusize), local_18);
    write_u32(platform::rel(0x8082_F170usize), local_1c);
    write_u32(platform::rel(0x8082_F174usize), global_28);
    write_u32(platform::rel(0x8082_F178usize), local_c);
    write_u32(platform::rel(0x8082_F17Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x8082_F150u32), platform::rel(0x8070_0C50u32), platform::rel(0x8082_F140u32), local_c, global_28, local_1c, local_18, local_14);
    result_9
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80700D10` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80700df0_80700d10(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8070_0DF0usize), field_30);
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
/// - Address: `0x80700F60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80700f60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807011F0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_807011f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80701240` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80701240() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80701250` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_80056cf0_80701250(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return this as u32;
        }
    }
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let field_40e = u32::from(read_u8((((object_4_2 as u32).wrapping_add(field_0 as i8 as u32)).wrapping_add(0x40E)) as usize));
    let chosen: u32;
    if field_40e == 0 {
        let field_3f8 = u32::from(read_u16(object_4_2 + 0x3F8));
        if field_3f8 == 1 {
            let result_2 = call2(0x8005_6CF0, object_4 as u32, 0x33);
            if result_2 == 0 {
                return result_2;
            }
        }
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xE0) as usize;
        let result_3 = call1(method, object_4 as u32);
        let chosen_2: u32;
        if result_3 == 0 {
            let result_4 = call1(0x8004_DD00, object_4 as u32);
            let chosen_3: u32;
            if result_4 == 0 {
                write_u16((((object_4_2 as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x3FA)) as usize, 0xA);
                write_u16((((object_4_2 as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x406)) as usize, 1);
                write_u8((((object_4_2 as u32).wrapping_add(field_0 as i8 as u32)).wrapping_add(0x40E)) as usize, 1);
                write_u32((((object_4_2 as u32).wrapping_add((field_0 as i8 as u32) << 2)).wrapping_add(0x3E0)) as usize, object_4 as u32);
                chosen_3 = (object_4_2 as u32).wrapping_add((field_0 as i8 as u32) << 2);
            } else {
                chosen_3 = result_4;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Writes fixed values, starting at `+0x80`.
///
/// # Original (untabled)
/// - Address: `0x80701350` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_80_80701350() -> u32 {
    let global = read_u32(0x8042_A220);
    if global == 0 {
        return 0x8043_0000;
    }
    let pointer = read_u32(0x8042_9C94) as usize;
    write_u32(pointer + 0x80, 0xFFFF_FFFF);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80701380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80701380() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80701590` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80701590() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_3FE8usize));
    let global_2 = read_u32(platform::rel(0x8080_3FF4usize));
    let global_3 = read_u32(platform::rel(0x8080_3FECusize));
    let global_4 = read_u32(platform::rel(0x8080_3FF0usize));
    let global_5 = read_u32(platform::rel(0x8080_3FF8usize));
    let global_6 = read_u32(platform::rel(0x8080_3FFCusize));
    let global_7 = read_u32(platform::rel(0x8080_4000usize));
    let global_8 = read_u32(platform::rel(0x8080_4004usize));
    let global_9 = read_u32(platform::rel(0x8080_4008usize));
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
    method_call(platform::rel(0x8082_F190u32), platform::rel(0x8080_4010u32), platform::rel(0x8080_4000u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F190usize), platform::rel(0x8080_4030u32));
    write_u32(platform::rel(0x8082_F19Cusize), local_20);
    write_u32(platform::rel(0x8082_F1A0usize), local_24);
    write_u32(platform::rel(0x8082_F1A4usize), local_28);
    write_u32(platform::rel(0x8082_F1A8usize), local_14);
    write_u32(platform::rel(0x8082_F1ACusize), local_18);
    write_u32(platform::rel(0x8082_F1B0usize), local_1c);
    write_u32(platform::rel(0x8082_F1B4usize), local_8);
    write_u32(platform::rel(0x8082_F1B8usize), local_c);
    write_u32(platform::rel(0x8082_F1BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_F190u32), platform::rel(0x8070_16A0u32), platform::rel(0x8082_F180u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80701700` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80701700(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80701790` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80701790(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80701BD0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80701bd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 50 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807043F0` (`d_basesNP`), 324 bytes.
pub unsafe fn step_through_80704050_807043f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x8082_F260u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_5 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_5, result_3, platform::rel(0x8082_F2A0u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x10) as usize;
            call1(method_6, (this + 0x394) as u32);
            call1(platform::rel(0x8070_4050usize), this as u32);
            call1(platform::rel(0x8070_40C0usize), this as u32);
            call1(platform::rel(0x8070_2E40usize), this as u32);
            call1(platform::rel(0x8070_2BC0usize), this as u32);
            call1(platform::rel(0x8070_3A40usize), this as u32);
            call1(platform::rel(0x8070_32E0usize), this as u32);
            call1(platform::rel(0x8070_3CA0usize), this as u32);
            call1(platform::rel(0x8070_2970usize), this as u32);
            call1(platform::rel(0x8070_4130usize), this as u32);
            call1(platform::rel(0x8070_2FD0usize), this as u32);
            call1(platform::rel(0x8070_3230usize), this as u32);
            call1(platform::rel(0x8070_2CE0usize), this as u32);
            call1(platform::rel(0x8070_3B40usize), this as u32);
            call1(platform::rel(0x8070_3390usize), this as u32);
            return 1;
        }
        let result_20 = call2(0x8006_4F50, this as u32, 0);
        if result_20 == 0 {
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_4 + 0x10) as usize;
            call1(method_7, (this + 0x394) as u32);
            call1(platform::rel(0x8070_4050usize), this as u32);
            call1(platform::rel(0x8070_40C0usize), this as u32);
            call1(platform::rel(0x8070_2E40usize), this as u32);
            call1(platform::rel(0x8070_2BC0usize), this as u32);
            call1(platform::rel(0x8070_3A40usize), this as u32);
            call1(platform::rel(0x8070_32E0usize), this as u32);
            call1(platform::rel(0x8070_3CA0usize), this as u32);
            call1(platform::rel(0x8070_2970usize), this as u32);
            call1(platform::rel(0x8070_4130usize), this as u32);
            call1(platform::rel(0x8070_2FD0usize), this as u32);
            call1(platform::rel(0x8070_3230usize), this as u32);
            call1(platform::rel(0x8070_2CE0usize), this as u32);
            call1(platform::rel(0x8070_3B40usize), this as u32);
            call1(platform::rel(0x8070_3390usize), this as u32);
            return 1;
        }
    } else {
        let object_394_5 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_5 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x8070_4050usize), this as u32);
        call1(platform::rel(0x8070_40C0usize), this as u32);
        call1(platform::rel(0x8070_2E40usize), this as u32);
        call1(platform::rel(0x8070_2BC0usize), this as u32);
        call1(platform::rel(0x8070_3A40usize), this as u32);
        call1(platform::rel(0x8070_32E0usize), this as u32);
        call1(platform::rel(0x8070_3CA0usize), this as u32);
        call1(platform::rel(0x8070_2970usize), this as u32);
        call1(platform::rel(0x8070_4130usize), this as u32);
        call1(platform::rel(0x8070_2FD0usize), this as u32);
        call1(platform::rel(0x8070_3230usize), this as u32);
        call1(platform::rel(0x8070_2CE0usize), this as u32);
        call1(platform::rel(0x8070_3B40usize), this as u32);
        call1(platform::rel(0x8070_3390usize), this as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80704540` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80702d90_80704540(this: usize) -> u32 {
    let object_478 = read_u32(this + 0x478) as usize;
    let method = read_u32(object_478 + 0x14) as usize;
    call1(method, (this + 0x478) as u32);
    let object_558 = read_u32(this + 0x558) as usize;
    let method_2 = read_u32(object_558 + 0x10) as usize;
    call1(method_2, (this + 0x558) as u32);
    call1(platform::rel(0x8070_2D90usize), this as u32);
    let field_e08 = u32::from(read_u8(this + 0xE08));
    if field_e08 != 0 {
        call1(platform::rel(0x8070_3C00usize), this as u32);
    }
    1
}

/// Calls `0x80043A30`.
///
/// # Original (untabled)
/// - Address: `0x807045F0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_80043a30_807045f0(this: usize, arg4: u32) -> u32 {
    let field_e0f = u32::from(read_u8(this + 0xE0F));
    if field_e0f != 0 {
        return 0;
    }
    let result = call2(0x8004_3A30, this as u32, arg4 as i8 as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704610` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704610() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704620` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704620() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704690() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807046A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807046a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807046F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807046f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704700` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704700() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704770` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704770() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80704780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80704780() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807049A0` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_807049a0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_4240usize));
    let global_2 = read_u32(platform::rel(0x8080_4244usize));
    let global_3 = read_u32(platform::rel(0x8080_4248usize));
    let global_4 = read_u32(platform::rel(0x8080_424Cusize));
    let global_5 = read_u32(platform::rel(0x8080_4250usize));
    let global_6 = read_u32(platform::rel(0x8080_4254usize));
    let global_7 = read_u32(platform::rel(0x8080_4258usize));
    let global_8 = read_u32(platform::rel(0x8080_425Cusize));
    let global_9 = read_u32(platform::rel(0x8080_4260usize));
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
    method_call(platform::rel(0x8082_F1E0u32), platform::rel(0x8080_42D0u32), platform::rel(0x8080_4258u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_F1E0usize), platform::rel(0x8080_4344u32));
    write_u32(platform::rel(0x8082_F1ECusize), local_8c);
    write_u32(platform::rel(0x8082_F1F0usize), local_90);
    write_u32(platform::rel(0x8082_F1F4usize), local_94);
    write_u32(platform::rel(0x8082_F1F8usize), local_80);
    write_u32(platform::rel(0x8082_F1FCusize), local_84);
    write_u32(platform::rel(0x8082_F200usize), local_88);
    write_u32(platform::rel(0x8082_F204usize), local_74);
    write_u32(platform::rel(0x8082_F208usize), local_78);
    write_u32(platform::rel(0x8082_F20Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F1E0u32), platform::rel(0x8070_4CE0u32), platform::rel(0x8082_F1D0u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_4264usize));
    let global_11 = read_u32(platform::rel(0x8080_4268usize));
    let global_12 = read_u32(platform::rel(0x8080_426Cusize));
    let global_13 = read_u32(platform::rel(0x8080_4270usize));
    let global_14 = read_u32(platform::rel(0x8080_4274usize));
    let global_15 = read_u32(platform::rel(0x8080_4278usize));
    let global_16 = read_u32(platform::rel(0x8080_427Cusize));
    let global_17 = read_u32(platform::rel(0x8080_4280usize));
    let global_18 = read_u32(platform::rel(0x8080_4284usize));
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
    method_call(platform::rel(0x8082_F220u32), platform::rel(0x8080_42ECu32), platform::rel(0x8080_427Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_F220usize), platform::rel(0x8080_4344u32));
    write_u32(platform::rel(0x8082_F22Cusize), local_68);
    write_u32(platform::rel(0x8082_F230usize), local_6c);
    write_u32(platform::rel(0x8082_F234usize), local_70);
    write_u32(platform::rel(0x8082_F238usize), local_5c);
    write_u32(platform::rel(0x8082_F23Cusize), local_60);
    write_u32(platform::rel(0x8082_F240usize), local_64);
    write_u32(platform::rel(0x8082_F244usize), local_50);
    write_u32(platform::rel(0x8082_F248usize), local_54);
    write_u32(platform::rel(0x8082_F24Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F220u32), platform::rel(0x8070_4CE0u32), platform::rel(0x8082_F210u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_4288usize));
    let global_20 = read_u32(platform::rel(0x8080_428Cusize));
    let global_21 = read_u32(platform::rel(0x8080_4290usize));
    let global_22 = read_u32(platform::rel(0x8080_4294usize));
    let global_23 = read_u32(platform::rel(0x8080_4298usize));
    let global_24 = read_u32(platform::rel(0x8080_429Cusize));
    let global_25 = read_u32(platform::rel(0x8080_42A0usize));
    let global_26 = read_u32(platform::rel(0x8080_42A4usize));
    let global_27 = read_u32(platform::rel(0x8080_42A8usize));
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
    method_call(platform::rel(0x8082_F260u32), platform::rel(0x8080_4308u32), platform::rel(0x8080_42A0u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F260usize), platform::rel(0x8080_4344u32));
    write_u32(platform::rel(0x8082_F26Cusize), local_44);
    write_u32(platform::rel(0x8082_F270usize), local_48);
    write_u32(platform::rel(0x8082_F274usize), local_4c);
    write_u32(platform::rel(0x8082_F278usize), local_38);
    write_u32(platform::rel(0x8082_F27Cusize), local_3c);
    write_u32(platform::rel(0x8082_F280usize), local_40);
    write_u32(platform::rel(0x8082_F284usize), local_2c);
    write_u32(platform::rel(0x8082_F288usize), local_30);
    write_u32(platform::rel(0x8082_F28Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F260u32), platform::rel(0x8070_4CE0u32), platform::rel(0x8082_F250u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_42ACusize));
    let global_29 = read_u32(platform::rel(0x8080_42B0usize));
    let global_30 = read_u32(platform::rel(0x8080_42B4usize));
    let global_31 = read_u32(platform::rel(0x8080_42B8usize));
    let global_32 = read_u32(platform::rel(0x8080_42BCusize));
    let global_33 = read_u32(platform::rel(0x8080_42C0usize));
    let global_34 = read_u32(platform::rel(0x8080_42C4usize));
    let global_35 = read_u32(platform::rel(0x8080_42C8usize));
    let global_36 = read_u32(platform::rel(0x8080_42CCusize));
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
    method_call(platform::rel(0x8082_F2A0u32), platform::rel(0x8080_4328u32), platform::rel(0x8080_42C4u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F2A0usize), platform::rel(0x8080_4344u32));
    write_u32(platform::rel(0x8082_F2ACusize), local_20);
    write_u32(platform::rel(0x8082_F2B0usize), local_24);
    write_u32(platform::rel(0x8082_F2B4usize), local_28);
    write_u32(platform::rel(0x8082_F2B8usize), local_14);
    write_u32(platform::rel(0x8082_F2BCusize), local_18);
    write_u32(platform::rel(0x8082_F2C0usize), local_1c);
    write_u32(platform::rel(0x8082_F2C4usize), global_28);
    write_u32(platform::rel(0x8082_F2C8usize), local_c);
    write_u32(platform::rel(0x8082_F2CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_F2A0u32), platform::rel(0x8070_4CE0u32), platform::rel(0x8082_F290u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80704D40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80704d40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80704DD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80704dd0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80704EB0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80704eb0() -> u32 {
    let result = call1(0x8016_28C0, 0x3F0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_4390u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80704F00` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_80077810_80704f00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8 = u32::from(read_u16(this + 8));
    write_u32(this + 0x3D8, 0);
    if field_8 == 0x251 {
        write_u32(this + 0x3D8, 1);
    }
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
        chosen = 2;
    } else {
        let field_4 = read_u32(this + 4);
        write_u32(this + 0x3D4, 0);
        write_u32(this + 0x3D0, field_4 & 0xF);
        write_u32(this + 0x3DC, (field_4 >> 8) & 0xFF);
        write_u32(this + 0x3E0, (field_4 >> 16) & 0xFF);
        if (field_4 >> 8) & 0xFF != 0 {
            if (field_4 >> 16) & 0xFF != 0 {
                write_u32(this + 0x3D4, 2);
            }
        }
        let field_3dc = read_u32(this + 0x3DC);
        if field_3dc == 0 {
            let field_3e0 = read_u32(this + 0x3E0);
            if field_3e0 != 0 {
                write_u32(this + 0x3D4, 1);
            }
        }
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call3(method, (this + 0x394) as u32, platform::rel(0x8082_F2E0u32), field_4);
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80705010` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_80705010(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80705040` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80705040() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80705050` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80705050() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80705060` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80705060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80705070` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80705070() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80705170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80705170() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80705180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80705180() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80705190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80705190() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807051A0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_807051a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80705200` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80705200() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_4470usize));
    let global_2 = read_u32(platform::rel(0x8080_4474usize));
    let global_3 = read_u32(platform::rel(0x8080_4478usize));
    let global_4 = read_u32(platform::rel(0x8080_447Cusize));
    let global_5 = read_u32(platform::rel(0x8080_4480usize));
    let global_6 = read_u32(platform::rel(0x8080_4484usize));
    let global_7 = read_u32(platform::rel(0x8080_4488usize));
    let global_8 = read_u32(platform::rel(0x8080_448Cusize));
    let global_9 = read_u32(platform::rel(0x8080_4490usize));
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
    method_call(platform::rel(0x8082_F2E0u32), platform::rel(0x8080_44B8u32), platform::rel(0x8080_4488u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F2E0usize), platform::rel(0x8080_44F8u32));
    write_u32(platform::rel(0x8082_F2ECusize), local_44);
    write_u32(platform::rel(0x8082_F2F0usize), local_48);
    write_u32(platform::rel(0x8082_F2F4usize), local_4c);
    write_u32(platform::rel(0x8082_F2F8usize), local_38);
    write_u32(platform::rel(0x8082_F2FCusize), local_3c);
    write_u32(platform::rel(0x8082_F300usize), local_40);
    write_u32(platform::rel(0x8082_F304usize), local_2c);
    write_u32(platform::rel(0x8082_F308usize), local_30);
    write_u32(platform::rel(0x8082_F30Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F2E0u32), platform::rel(0x8070_53C0u32), platform::rel(0x8082_F2D0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_4494usize));
    let global_11 = read_u32(platform::rel(0x8080_4498usize));
    let global_12 = read_u32(platform::rel(0x8080_449Cusize));
    let global_13 = read_u32(platform::rel(0x8080_44A0usize));
    let global_14 = read_u32(platform::rel(0x8080_44A4usize));
    let global_15 = read_u32(platform::rel(0x8080_44A8usize));
    let global_16 = read_u32(platform::rel(0x8080_44ACusize));
    let global_17 = read_u32(platform::rel(0x8080_44B0usize));
    let global_18 = read_u32(platform::rel(0x8080_44B4usize));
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
    method_call(platform::rel(0x8082_F320u32), platform::rel(0x8080_44D8u32), platform::rel(0x8080_44ACu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F320usize), platform::rel(0x8080_44F8u32));
    write_u32(platform::rel(0x8082_F32Cusize), local_20);
    write_u32(platform::rel(0x8082_F330usize), local_24);
    write_u32(platform::rel(0x8082_F334usize), local_28);
    write_u32(platform::rel(0x8082_F338usize), local_14);
    write_u32(platform::rel(0x8082_F33Cusize), local_18);
    write_u32(platform::rel(0x8082_F340usize), local_1c);
    write_u32(platform::rel(0x8082_F344usize), global_10);
    write_u32(platform::rel(0x8082_F348usize), local_c);
    write_u32(platform::rel(0x8082_F34Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_F320u32), platform::rel(0x8070_53C0u32), platform::rel(0x8082_F310u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80705420` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80705420(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807054B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807054b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807055C0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807055c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80705940` (`d_basesNP`), 316 bytes.
pub unsafe fn step_through_80705710_80705940(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C61Cusize));
    let global_2 = read_f32(platform::rel(0x807C_C624usize));
    let global_3 = read_f32(platform::rel(0x807C_C618usize));
    let global_4 = read_f32(platform::rel(0x807C_C628usize));
    let global_5 = read_f32(platform::rel(0x807C_C620usize));
    let global_6 = read_f32(platform::rel(0x807C_C62Cusize));
    write_f32(this + 0xB4, global_2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_6);
    let method_call = platform::guest_fn!(platform::rel(0x8070_5710usize), fn(u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_5, global_4, global_3, global, global_2);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x10, 0x4330_0000);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C640usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C640usize) + 4)));
    write_u32(stack + 0x14, (field_4 & 0xF).wrapping_add(1));
    let global_8 = read_f32(platform::rel(0x807C_C630usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_9 = read_f32(platform::rel(0x807C_C638usize));
    let global_10 = read_f32(platform::rel(0x807C_C634usize));
    let global_11 = read_f32(platform::rel(0x807C_C620usize));
    write_f32(this + 0x404, fsubs(local_18, global_7));
    let global_12 = read_f32(platform::rel(0x807C_C61Cusize));
    write_f32(this + 0x3FC, fsubs(f64::from((f64::from(global_8) * f64::from(fsubs(local_18, global_7))) as f32), f64::from(global_10)));
    write_f32(this + 0x400, fsubs(f64::from((f64::from(global_9) * f64::from(fsubs(local_18, global_7))) as f32), f64::from(global_11)));
    write_f32(stack, global_12);
    write_f32(stack + 4, fsubs(local_18, global_7));
    write_f32(stack + 8, global_12);
    let method_call = platform::guest_fn!(platform::rel(0x8070_57C0usize), fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, stack as u32, fsubs(f64::from((f64::from(global_9) * f64::from(fsubs(local_18, global_7))) as f32), f64::from(global_11)), (f64::from(global_9) * f64::from(fsubs(local_18, global_7))) as f32, fsubs(f64::from((f64::from(global_8) * f64::from(fsubs(local_18, global_7))) as f32), f64::from(global_10)), (f64::from(global_8) * f64::from(fsubs(local_18, global_7))) as f32, fsubs(local_18, global_7));
    call2(platform::rel(0x8070_5890usize), this as u32, (field_4 & 0xF).wrapping_add(3));
    call2(0x8016_A000, (this + 0x3B4) as u32, (this + 0x3F4) as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3B4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3B4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3B4) as u32, 0);
    1
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x80705A80` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_80705a80(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80705AB0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a0f0_80705ab0(this: usize) -> u32 {
    call3(0x8016_A0F0, (this + 0x3B4) as u32, 2, 1);
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80705B80` (`d_basesNP`), 132 bytes.
pub unsafe fn create_80705b80() -> u32 {
    let result = call1(0x8016_28C0, 0x4C8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_4680u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8080_4680u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3F0));
        call5(0x802D_C9A0, result.wrapping_add(0x438), platform::rel(0x8070_5C10u32), platform::rel(0x8070_5C20u32), 0xC, 0xC);
    }
    result
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80705C10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80705c10(this: usize) {
    write_u32(this, 0);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80706060` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80706440_80706060(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8070_6440usize), this as u32);
    call1(platform::rel(0x8070_6110usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807060C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_807060c0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807060F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807060f0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80706100` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80706100() -> u32 {
    1
}

/// Stores 7 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x807064D0` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_e8_807064d0(this: usize) {
    let global = read_f32(platform::rel(0x807C_C6C4usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x3FC, 0);
    write_u16(this + 0x3FE, 0);
    write_u16(this + 0x400, 0);
    write_u32(this + 0x40C, 0x3C);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80706500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80706500() {
}

/// Writes fixed values, starting at `+0x3FE`.
///
/// # Original (untabled)
/// - Address: `0x80706670` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3fe_80706670(this: usize) {
    write_u16(this + 0x3FE, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80706680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80706680() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80706A10` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80706a10() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_4760usize));
    let global_2 = read_u32(platform::rel(0x8080_4764usize));
    let global_3 = read_u32(platform::rel(0x8080_4768usize));
    let global_4 = read_u32(platform::rel(0x8080_476Cusize));
    let global_5 = read_u32(platform::rel(0x8080_4770usize));
    let global_6 = read_u32(platform::rel(0x8080_4774usize));
    let global_7 = read_u32(platform::rel(0x8080_4778usize));
    let global_8 = read_u32(platform::rel(0x8080_477Cusize));
    let global_9 = read_u32(platform::rel(0x8080_4780usize));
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
    method_call(platform::rel(0x8082_F360u32), platform::rel(0x8080_47A8u32), platform::rel(0x8080_4778u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F360usize), platform::rel(0x8080_47D8u32));
    write_u32(platform::rel(0x8082_F36Cusize), local_44);
    write_u32(platform::rel(0x8082_F370usize), local_48);
    write_u32(platform::rel(0x8082_F374usize), local_4c);
    write_u32(platform::rel(0x8082_F378usize), local_38);
    write_u32(platform::rel(0x8082_F37Cusize), local_3c);
    write_u32(platform::rel(0x8082_F380usize), local_40);
    write_u32(platform::rel(0x8082_F384usize), local_2c);
    write_u32(platform::rel(0x8082_F388usize), local_30);
    write_u32(platform::rel(0x8082_F38Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F360u32), platform::rel(0x8070_6BD0u32), platform::rel(0x8082_F350u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_4784usize));
    let global_11 = read_u32(platform::rel(0x8080_4788usize));
    let global_12 = read_u32(platform::rel(0x8080_478Cusize));
    let global_13 = read_u32(platform::rel(0x8080_4790usize));
    let global_14 = read_u32(platform::rel(0x8080_4794usize));
    let global_15 = read_u32(platform::rel(0x8080_4798usize));
    let global_16 = read_u32(platform::rel(0x8080_479Cusize));
    let global_17 = read_u32(platform::rel(0x8080_47A0usize));
    let global_18 = read_u32(platform::rel(0x8080_47A4usize));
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
    method_call(platform::rel(0x8082_F3A0u32), platform::rel(0x8080_47C0u32), platform::rel(0x8080_479Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F3A0usize), platform::rel(0x8080_47D8u32));
    write_u32(platform::rel(0x8082_F3ACusize), local_20);
    write_u32(platform::rel(0x8082_F3B0usize), local_24);
    write_u32(platform::rel(0x8082_F3B4usize), local_28);
    write_u32(platform::rel(0x8082_F3B8usize), local_14);
    write_u32(platform::rel(0x8082_F3BCusize), local_18);
    write_u32(platform::rel(0x8082_F3C0usize), local_1c);
    write_u32(platform::rel(0x8082_F3C4usize), global_10);
    write_u32(platform::rel(0x8082_F3C8usize), local_c);
    write_u32(platform::rel(0x8082_F3CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_F3A0u32), platform::rel(0x8070_6BD0u32), platform::rel(0x8082_F390u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80706C30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80706c30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80706CC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80706cc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80706F90` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80706f90(arg3: u32, arg4: u32) {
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
/// - Address: `0x80706FF0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80706ff0() -> u32 {
    let result = call1(0x8016_28C0, 0x3E8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_4900u32));
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807070A0` (`d_basesNP`), 520 bytes.
pub unsafe fn step_through_8008dd50_807070a0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x38E, 0);
    write_u8(this + 0x3E1, ((field_4 >> 12) & 1) as u8);
    write_u8(this + 0x3E2, field_4 as u8);
    let global = read_u32(0x8042_9E70);
    let result = call6(0x8008_DD50, global, (this + 0xAC) as u32, field_4 & 0xFF, (this + 0x3DA) as u32, 0x8043_0000, field_4);
    if result == 0 {
        let object_3e1 = u32::from(read_u8(this + 0x3E1));
        let field_4_2 = read_u32(this + 4);
        let field_7fbd3e60 = u32::from(read_u8(object_3e1.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x3DA, (((field_7fbd3e60 as i8 as u32).wrapping_mul(field_4_2.rotate_left(16) & 0xF000)).wrapping_add(0xC000)) as u16);
    }
    let field_4_3 = read_u32(this + 4);
    let chosen: u32;
    if (field_4_3 >> 20) & 7 >= 7 {
        chosen = 0;
    } else {
        chosen = (field_4_3 >> 20) & 7;
    }
    let field_4_4 = read_u32(this + 4);
    let field_3da = read_u16(this + 0x3DA) as i16 as u32;
    let field_7f8338e0 = read_u16(((chosen << 1).wrapping_add(platform::rel(0x807C_C720u32))) as usize) as i16 as u32;
    write_u16(this + 0x3D8, field_7f8338e0 as u16);
    write_u8(this + 0x3E0, ((field_4_4 >> 16) & 3) as u8);
    write_u16(this + 0x104, field_3da as u16);
    write_u8(this + 0x3E3, ((field_4_4 >> 10) & 3) as u8);
    let pointer = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer + 0x0009_0115, ((field_4_4 >> 10) & 3) as u8);
    let global_2 = u32::from(read_u8(0x8042_9D19));
    let chosen_2: u32;
    if global_2 != 0 {
        let pointer_2 = read_u32(0x8042_A078) as usize;
        let global_3 = read_u32(0x8042_9D20);
        let field_0 = read_u32(pointer_2);
        let field_4_5 = read_u32(pointer_2 + 4);
        let global_4 = read_u32(0x8042_9D24);
        if (field_4_5 & global_4) | (field_0 & global_3) != 0 {
            let field_3e0 = u32::from(read_u8(this + 0x3E0));
            if field_3e0 == 0 {
                let object_3e1_2 = u32::from(read_u8(this + 0x3E1));
                let field_4_6 = read_u32(this + 4);
                let field_7fbd3e60_2 = u32::from(read_u8(object_3e1_2.wrapping_sub(0x7FBD_3E60) as usize));
                let field_3da_2 = read_u16(this + 0x3DA) as i16 as u32;
                write_u16(this + 0x104, (field_3da_2.wrapping_add((field_7fbd3e60_2 as i8 as u32).wrapping_mul(field_4_6.rotate_left(20) & 0xF000))) as u16);
                let object_394 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394 + 0x18) as usize;
                call4(method, (this + 0x394) as u32, platform::rel(0x8082_F420u32), field_7fbd3e60_2 as i8 as u32, field_3da_2);
                return 1;
            }
            if field_3e0 == 1 {
                let field_3e1 = u32::from(read_u8(this + 0x3E1));
                write_u8(this + 0x3E1, (field_3e1 ^ 1) as u8);
            }
        }
        chosen_2 = field_4_5;
    } else {
        chosen_2 = field_3da;
    }
    let field_3e0_2 = u32::from(read_u8(this + 0x3E0));
    if field_3e0_2 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call4(method_2, (this + 0x394) as u32, platform::rel(0x8082_F3E0u32), chosen_2, (field_4_4 >> 16) & 3);
    } else {
        if field_3e0_2 == 1 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_3 + 0x18) as usize;
            call4(method_3, (this + 0x394) as u32, platform::rel(0x8082_F460u32), chosen_2, (field_4_4 >> 16) & 3);
        } else {
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394_4 + 0x18) as usize;
            call4(method_4, (this + 0x394) as u32, platform::rel(0x8082_F420u32), chosen_2, (field_4_4 >> 16) & 3);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807072B0` (`d_basesNP`), 284 bytes.
pub unsafe fn call_slot_10_807072b0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = u32::from(read_u8(0x8042_9CFA));
    if global & 8 == 0 {
        write_u8(this + 0x3DE, 0);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
    }
    let field_3e3 = u32::from(read_u8(this + 0x3E3));
    if field_3e3 != 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u32(stack + 0x14, field_104 ^ 0x8000_0000);
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C738usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C738usize) + 4)));
        write_u32(stack + 0x10, 0x4330_0000);
        let global_3 = read_f32(platform::rel(0x807C_C730usize));
        let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        let global_4 = read_f32(platform::rel(0x807C_C734usize));
        let chosen: f32;
        if (((f64::from(fsubs(local_18, global_2)) / f64::from(global_3)) as f32).abs()) >= global_4 {
            chosen = fsubs(f64::from(((f64::from(fsubs(local_18, global_2)) / f64::from(global_3)) as f32).abs()), f64::from(global_4));
        } else {
            chosen = fsubs(f64::from(global_4), f64::from(((f64::from(fsubs(local_18, global_2)) / f64::from(global_3)) as f32).abs()));
        }
        let global_5 = read_f32(platform::rel(0x807C_C734usize));
        let pointer = read_u32(0x8042_9DD0) as usize;
        write_u8(pointer + 0x0009_0114, 3);
        let pointer_2 = read_u32(0x8042_9DD0) as usize;
        write_f32(pointer_2 + 0x0009_0110, fsubs(f64::from(global_5), f64::from((f64::from(fsubs(f64::from(global_5), f64::from(chosen))) * f64::from((f64::from(fsubs(f64::from(global_5), f64::from(chosen))) * f64::from(fsubs(f64::from(global_5), f64::from(chosen)))) as f32)) as f32)));
        let pointer_3 = read_u32(0x8042_9DD0) as usize;
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(pointer_3 + 0x0009_0104, field_ac);
        write_f32(pointer_3 + 0x0009_0108, field_b0);
        write_f32(stack, field_ac);
        write_f32(stack + 4, field_b0);
        write_f32(stack + 8, field_b4);
        write_f32(pointer_3 + 0x0009_010C, field_b4);
    }
    1
}

/// Stores 5 fields, starting at `+0x3DE`.
///
/// # Original (untabled)
/// - Address: `0x80707450` (`d_basesNP`), 72 bytes.
pub unsafe fn copy_into_3de_80707450(this: usize) {
    let field_4 = read_u32(this + 4);
    let field_3da = read_u16(this + 0x3DA) as i16 as u32;
    let field_7fbd3e60 = u32::from(read_u8(((((field_4 >> 12) & 1) ^ 1).wrapping_sub(0x7FBD_3E60)) as usize));
    let field_3d8 = read_u16(this + 0x3D8) as i16 as u32;
    write_u8(this + 0x3DE, 1);
    write_u8(this + 0x3DF, 0);
    write_u8(this + 0x3E1, (((field_4 >> 12) & 1) ^ 1) as u8);
    write_u32(this + 0x3D0, field_3d8.wrapping_mul(field_7fbd3e60 as i8 as u32));
    write_u16(this + 0x3DC, field_3da as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807074A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807074a0() {
}

/// Stores 6 fields, starting at `+0x3DE`.
///
/// # Original (untabled)
/// - Address: `0x807075A0` (`d_basesNP`), 104 bytes.
pub unsafe fn copy_into_3de_807075a0(this: usize) {
    let field_4 = read_u32(this + 4);
    let field_3e0 = u32::from(read_u8(this + 0x3E0));
    let field_7fbd3e60 = u32::from(read_u8((((field_4 >> 12) & 1).wrapping_sub(0x7FBD_3E60)) as usize));
    let field_3d8 = read_u16(this + 0x3D8) as i16 as u32;
    write_u8(this + 0x3DE, 1);
    write_u8(this + 0x3DF, 0);
    write_u8(this + 0x3E1, ((field_4 >> 12) & 1) as u8);
    write_u32(this + 0x3D0, field_3d8.wrapping_mul(field_7fbd3e60 as i8 as u32));
    if field_3e0 == 0 {
        let field_3da = read_u16(this + 0x3DA) as i16 as u32;
        write_u16(this + 0x3DC, (field_3da.wrapping_add((field_7fbd3e60 as i8 as u32).wrapping_mul(field_4.rotate_left(20) & 0xF000))) as u16);
        return;
    }
    let field_3da_2 = read_u16(this + 0x3DA) as i16 as u32;
    write_u16(this + 0x3DC, field_3da_2 as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80707610` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80707610() {
}

/// Stores 2 fields, starting at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x807077C0` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_3d0_807077c0(this: usize) {
    let field_3e1 = u32::from(read_u8(this + 0x3E1));
    if field_3e1 != 0 {
        let field_3d8 = read_u16(this + 0x3D8) as i16 as u32;
        write_u32(this + 0x3D0, 0u32.wrapping_sub(field_3d8) << 12);
        return;
    }
    let field_3d8_2 = read_u16(this + 0x3D8) as i16 as u32;
    write_u32(this + 0x3D0, field_3d8_2 << 12);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807077F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807077f0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80707940` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80707940() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_49E0usize));
    let global_2 = read_u32(platform::rel(0x8080_49E4usize));
    let global_3 = read_u32(platform::rel(0x8080_49E8usize));
    let global_4 = read_u32(platform::rel(0x8080_49ECusize));
    let global_5 = read_u32(platform::rel(0x8080_49F0usize));
    let global_6 = read_u32(platform::rel(0x8080_49F4usize));
    let global_7 = read_u32(platform::rel(0x8080_49F8usize));
    let global_8 = read_u32(platform::rel(0x8080_49FCusize));
    let global_9 = read_u32(platform::rel(0x8080_4A00usize));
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
    method_call(platform::rel(0x8082_F3E0u32), platform::rel(0x8080_4A4Cu32), platform::rel(0x8080_49F8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_F3E0usize), platform::rel(0x8080_4AB0u32));
    write_u32(platform::rel(0x8082_F3ECusize), local_68);
    write_u32(platform::rel(0x8082_F3F0usize), local_6c);
    write_u32(platform::rel(0x8082_F3F4usize), local_70);
    write_u32(platform::rel(0x8082_F3F8usize), local_5c);
    write_u32(platform::rel(0x8082_F3FCusize), local_60);
    write_u32(platform::rel(0x8082_F400usize), local_64);
    write_u32(platform::rel(0x8082_F404usize), local_50);
    write_u32(platform::rel(0x8082_F408usize), local_54);
    write_u32(platform::rel(0x8082_F40Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F3E0u32), platform::rel(0x8070_7BC0u32), platform::rel(0x8082_F3D0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8080_4A04usize));
    let global_11 = read_u32(platform::rel(0x8080_4A08usize));
    let global_12 = read_u32(platform::rel(0x8080_4A0Cusize));
    let global_13 = read_u32(platform::rel(0x8080_4A10usize));
    let global_14 = read_u32(platform::rel(0x8080_4A14usize));
    let global_15 = read_u32(platform::rel(0x8080_4A18usize));
    let global_16 = read_u32(platform::rel(0x8080_4A1Cusize));
    let global_17 = read_u32(platform::rel(0x8080_4A20usize));
    let global_18 = read_u32(platform::rel(0x8080_4A24usize));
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
    method_call(platform::rel(0x8082_F420u32), platform::rel(0x8080_4A70u32), platform::rel(0x8080_4A1Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F420usize), platform::rel(0x8080_4AB0u32));
    write_u32(platform::rel(0x8082_F42Cusize), local_44);
    write_u32(platform::rel(0x8082_F430usize), local_48);
    write_u32(platform::rel(0x8082_F434usize), local_4c);
    write_u32(platform::rel(0x8082_F438usize), local_38);
    write_u32(platform::rel(0x8082_F43Cusize), local_3c);
    write_u32(platform::rel(0x8082_F440usize), local_40);
    write_u32(platform::rel(0x8082_F444usize), local_2c);
    write_u32(platform::rel(0x8082_F448usize), local_30);
    write_u32(platform::rel(0x8082_F44Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F420u32), platform::rel(0x8070_7BC0u32), platform::rel(0x8082_F410u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_4A28usize));
    let global_20 = read_u32(platform::rel(0x8080_4A2Cusize));
    let global_21 = read_u32(platform::rel(0x8080_4A30usize));
    let global_22 = read_u32(platform::rel(0x8080_4A34usize));
    let global_23 = read_u32(platform::rel(0x8080_4A38usize));
    let global_24 = read_u32(platform::rel(0x8080_4A3Cusize));
    let global_25 = read_u32(platform::rel(0x8080_4A40usize));
    let global_26 = read_u32(platform::rel(0x8080_4A44usize));
    let global_27 = read_u32(platform::rel(0x8080_4A48usize));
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
    method_call(platform::rel(0x8082_F460u32), platform::rel(0x8080_4A90u32), platform::rel(0x8080_4A40u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F460usize), platform::rel(0x8080_4AB0u32));
    write_u32(platform::rel(0x8082_F46Cusize), local_20);
    write_u32(platform::rel(0x8082_F470usize), local_24);
    write_u32(platform::rel(0x8082_F474usize), local_28);
    write_u32(platform::rel(0x8082_F478usize), local_14);
    write_u32(platform::rel(0x8082_F47Cusize), local_18);
    write_u32(platform::rel(0x8082_F480usize), local_1c);
    write_u32(platform::rel(0x8082_F484usize), global_19);
    write_u32(platform::rel(0x8082_F488usize), local_c);
    write_u32(platform::rel(0x8082_F48Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_F460u32), platform::rel(0x8070_7BC0u32), platform::rel(0x8082_F450u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80707C20` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80707c20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80707CB0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80707cb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80707D90` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8008c3e0_80707d90(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D0, field_4 & 0xF);
    write_u32(this + 0x3DC, (field_4 >> 4) & 0xF);
    write_u32(this + 0x3E0, (field_4 >> 8) & 0xF);
    write_u32(this + 0x3D4, (field_4 >> 12) & 0xF);
    write_u32(this + 0x3D8, (field_4 >> 16) & 0xF);
    call6(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_C740u32), (field_4 >> 12) & 0xF, (field_4 >> 8) & 0xF, (field_4 >> 4) & 0xF);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_F4A0u32));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80708050` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80708050() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80708060` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80708060() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807081C0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_807081c0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_4BD8usize));
    let global_2 = read_u32(platform::rel(0x8080_4BE4usize));
    let global_3 = read_u32(platform::rel(0x8080_4BDCusize));
    let global_4 = read_u32(platform::rel(0x8080_4BE0usize));
    let global_5 = read_u32(platform::rel(0x8080_4BE8usize));
    let global_6 = read_u32(platform::rel(0x8080_4BECusize));
    let global_7 = read_u32(platform::rel(0x8080_4BF0usize));
    let global_8 = read_u32(platform::rel(0x8080_4BF4usize));
    let global_9 = read_u32(platform::rel(0x8080_4BF8usize));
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
    method_call(platform::rel(0x8082_F4A0u32), platform::rel(0x8080_4C00u32), platform::rel(0x8080_4BF0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F4A0usize), platform::rel(0x8080_4C20u32));
    write_u32(platform::rel(0x8082_F4ACusize), local_20);
    write_u32(platform::rel(0x8082_F4B0usize), local_24);
    write_u32(platform::rel(0x8082_F4B4usize), local_28);
    write_u32(platform::rel(0x8082_F4B8usize), local_14);
    write_u32(platform::rel(0x8082_F4BCusize), local_18);
    write_u32(platform::rel(0x8082_F4C0usize), local_1c);
    write_u32(platform::rel(0x8082_F4C4usize), local_8);
    write_u32(platform::rel(0x8082_F4C8usize), local_c);
    write_u32(platform::rel(0x8082_F4CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_F4A0u32), platform::rel(0x8070_82D0u32), platform::rel(0x8082_F490u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80708330` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80708330(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807083C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807083c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80708830` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_1c_80708830(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80708980` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_80708980(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80708A60` (`d_basesNP`), 252 bytes.
pub unsafe fn create_80708a60() -> u32 {
    let result = call1(0x8016_28C0, 0x2480);
    if result != 0 {
        call1(0x8006_C6D0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_50E0u32));
        call2(0x8006_9020, result.wrapping_add(0x128), platform::rel(0x8080_50E0u32));
        call1(0x8016_A010, result.wrapping_add(0x144));
        write_u32(result.wrapping_add(0x144) as usize, platform::rel(0x8080_5140u32));
        call5(0x802D_C9A0, result.wrapping_add(0x1F0), platform::rel(0x8064_D780u32), platform::rel(0x8060_1D10u32), 8, 0x64);
        call5(0x802D_C9A0, result.wrapping_add(0xCE0), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x64);
        call1(0x8016_A010, result.wrapping_add(0x12BC));
        write_u32(result.wrapping_add(0x12BC) as usize, platform::rel(0x8080_5140u32));
        call5(0x802D_C9A0, result.wrapping_add(0x1368), platform::rel(0x8064_D780u32), platform::rel(0x8060_1D10u32), 8, 0x64);
        call5(0x802D_C9A0, result.wrapping_add(0x1E58), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x64);
        write_u32(result.wrapping_add(0x2434) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80708B60` (`d_basesNP`), 152 bytes.
pub unsafe fn destroy_80708b60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xB9C), platform::rel(0x8060_1CD0u32), 0xC, 0x64);
        call4(0x802D_CA98, arg3.wrapping_add(0xAC), platform::rel(0x8060_1D10u32), 8, 0x64);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80709C40` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80709c40(this: usize) -> u32 {
    let field_244c = u32::from(read_u8(this + 0x244C));
    if field_244c == 7 {
        let object_144 = read_u32(this + 0x144) as usize;
        let method_3 = read_u32(object_144 + 0x14) as usize;
        call1(method_3, (this + 0x144) as u32);
        let object_12bc = read_u32(this + 0x12BC) as usize;
        let method = read_u32(object_12bc + 0x14) as usize;
        call1(method, (this + 0x12BC) as u32);
    } else {
        if field_244c == 6 {
            let object_144_2 = read_u32(this + 0x144) as usize;
            let method_2 = read_u32(object_144_2 + 0x14) as usize;
            call1(method_2, (this + 0x144) as u32);
        }
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80709CC0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8016a5d0_80709cc0(this: usize) -> u32 {
    let field_244c = u32::from(read_u8(this + 0x244C));
    if field_244c == 7 {
        let result = call1(0x8016_A5D0, this as u32);
        let field_13c = read_u32(this + 0x13C);
        if field_13c == result {
            return 1;
        }
        let object_12bc = read_u32(this + 0x12BC) as usize;
        let method_3 = read_u32(object_12bc + 0x10) as usize;
        call1(method_3, (this + 0x12BC) as u32);
        let object_144 = read_u32(this + 0x144) as usize;
        let method = read_u32(object_144 + 0x10) as usize;
        call1(method, (this + 0x144) as u32);
    } else {
        if field_244c == 6 {
            let result_4 = call1(0x8016_A5D0, this as u32);
            let field_13c_2 = read_u32(this + 0x13C);
            if field_13c_2 != result_4 {
                let object_144_2 = read_u32(this + 0x144) as usize;
                let method_2 = read_u32(object_144_2 + 0x10) as usize;
                call1(method_2, (this + 0x144) as u32);
            }
        }
    }
    1
}

/// Calls `0x8000A3D0`.
///
/// # Original (untabled)
/// - Address: `0x80709D60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000a3d0_80709d60(arg3: u32) -> u32 {
    let result = call1(0x8000_A3D0, arg3);
    result
}

/// Calls `0x8000A3D0`.
///
/// # Original (untabled)
/// - Address: `0x80709D70` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000a3d0_80709d70(arg3: u32) -> u32 {
    let result = call1(0x8000_A3D0, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80709D80` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_802dca98_80709d80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x12BC) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x1E58), platform::rel(0x8060_1CD0u32), 0xC, 0x64);
            call4(0x802D_CA98, arg3.wrapping_add(0x1368), platform::rel(0x8060_1D10u32), 8, 0x64);
            if arg3.wrapping_add(0x12BC) != 0 {
                if arg3.wrapping_add(0x12BC) != 0 {
                    call2(0x8016_A030, arg3.wrapping_add(0x12BC), 0);
                }
            }
        }
        if arg3.wrapping_add(0x144) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0xCE0), platform::rel(0x8060_1CD0u32), 0xC, 0x64);
            call4(0x802D_CA98, arg3.wrapping_add(0x1F0), platform::rel(0x8060_1D10u32), 8, 0x64);
            if arg3.wrapping_add(0x144) != 0 {
                if arg3.wrapping_add(0x144) != 0 {
                    call2(0x8016_A030, arg3.wrapping_add(0x144), 0);
                }
            }
        }
        call2(0x8006_9060, arg3.wrapping_add(0x128), 0xFFFF_FFFF);
        call2(0x8006_C7F0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80709F80` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80709f80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070A0B0` (`d_basesNP`), 368 bytes.
pub unsafe fn step_through_80709fc0_8070a0b0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x6A0, field_ac);
    write_f32(this + 0x6A4, field_b0);
    write_f32(this + 0x6A8, field_b4);
    let global = read_f32(platform::rel(0x8082_F4D8usize));
    let global_2 = read_f32(platform::rel(0x8082_F4D4usize));
    let global_3 = read_f32(platform::rel(0x8082_F4D0usize));
    write_f32(stack + 8, fadds(f64::from(field_b4), f64::from(global)));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(global_3)));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global_2)));
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global_3)));
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global_2)));
    write_f32(this + 0xB4, fadds(f64::from(field_b4), f64::from(global)));
    let method_call = platform::guest_fn!(platform::rel(0x8070_9FC0usize), fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_F4D0u32), fadds(f64::from(field_b0), f64::from(global_2)), fadds(f64::from(field_b4), f64::from(global)), field_b4, field_b0, field_ac);
    let global_4 = read_f32(platform::rel(0x807C_C898usize));
    let global_5 = read_f32(platform::rel(0x807C_C89Cusize));
    let global_6 = read_f32(platform::rel(0x807C_C8A0usize));
    let global_7 = read_f32(platform::rel(0x807C_C8A4usize));
    write_f32(this + 0xDC, global_4);
    let global_8 = read_f32(platform::rel(0x807C_C8A8usize));
    write_f32(this + 0xE0, global_4);
    let global_9 = read_f32(platform::rel(0x807C_C8ACusize));
    write_f32(this + 0xE4, global_4);
    let global_10 = read_f32(platform::rel(0x807C_C8B0usize));
    write_f32(this + 0x320, global_5);
    let global_11 = read_f32(platform::rel(0x807C_C8B4usize));
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_7);
    write_f32(stack + 0xC, global_4);
    write_f32(stack + 0x10, global_4);
    write_f32(stack + 0x14, global_4);
    write_f32(stack + 0x18, global_8);
    write_f32(stack + 0x1C, global_9);
    write_f32(stack + 0x20, global_10);
    write_f32(stack + 0x24, global_11);
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5BC) as u32, this as u32, (stack + 0x18) as u32, 3, field_38f, (stack + 0xC) as u32, global_10, global_9, global_8, global_7, global_6, global_5, global_4);
    write_u16(this + 0x6FA, 0);
    write_u32(this + 0x5FC, 0);
    write_u32(this + 0x600, 0);
    write_u32(this + 0x604, 0);
    call1(0x8007_F900, (this + 0x5BC) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_C848u32), platform::rel(0x807C_C838u32), platform::rel(0x807C_C860u32));
    call1(platform::rel(0x8070_A4B0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x8082_F4E8u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070A290` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_80095240_8070a290(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8009_5240, this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result_2 = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result_2 as usize) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method, result_2, platform::rel(0x8082_F4E8u32));
    if result_3 != 0 {
        let field_6e4 = read_f32(this + 0x6E4);
        let field_6e8 = read_f32(this + 0x6E8);
        let field_6ec = read_f32(this + 0x6EC);
        write_f32(this + 0xAC, field_6e4);
        write_f32(this + 0xB0, field_6e8);
        write_f32(this + 0xB4, field_6ec);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let global = read_f32(platform::rel(0x807C_C8B8usize));
    write_f32(object_6d8 + 0x62C, field_ac);
    write_f32(object_6d8 + 0x630, field_b0);
    write_f32(object_6d8 + 0x634, global);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, global);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070A350` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8070a3b0_8070a350(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(platform::rel(0x8070_A3B0usize), arg3);
        call1(platform::rel(0x8070_A680usize), arg3);
    }
    let result_3 = call2(0x8009_5480, arg3, arg4);
    result_3
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8070A450` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8070a450(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Stores to `+0x6D8`.
///
/// # Original (untabled)
/// - Address: `0x8070A730` (`d_basesNP`), 8 bytes.
pub unsafe fn set_6d8_8070a730(this: usize, arg4: u32) {
    write_u32(this + 0x6D8, arg4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070A7B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070a7b0() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x8070AB20` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_8070ab20(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070AB30` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_8006cde0_8070ab30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: f32;
    let chosen_2: f32;
    if field_348 == field_459 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u32(stack + 4, field_104 ^ 0x8000_0000);
        let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C8F0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C8F0usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_2 = read_f32(platform::rel(0x807C_C894usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u32(stack + 0xC, fctiwz(fadds(f64::from(fsubs(local_8, global)), f64::from(global_2))));
        let local_14 = read_u32(stack + 0xC);
        write_u16(this + 0x104, local_14 as u16);
        chosen = global as f32;
        chosen_2 = global_2;
    } else {
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        write_u32(stack + 0xC, field_104_2 ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_C8F0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_C8F0usize) + 4)));
        write_u32(stack + 8, 0x4330_0000);
        let global_4 = read_f32(platform::rel(0x807C_C894usize));
        let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
        write_u32(stack + 4, fctiwz(fsubs(f64::from(fsubs(local_10, global_3)), f64::from(global_4))));
        let local_c = read_u32(stack + 4);
        write_u16(this + 0x104, local_c as u16);
        chosen = global_3 as f32;
        chosen_2 = global_4;
    }
    write_u32(this + 0x274, 0);
    let method_call = platform::guest_fn!(0x8006_4F50, fn(u32, u32, u32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, 0, platform::rel(0x807C_C870u32), chosen, chosen_2);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070AC20` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80241710_8070ac20(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 == 1 {
        call2(0x8024_1710, arg5, stack as u32);
        let object_4 = read_u32(this + 4) as usize;
        let field_700 = read_f32(object_4 + 0x700);
        write_f32(stack + 8, field_700);
        let result_2 = call3(0x8024_1AA0, arg5, stack as u32, object_4 as u32);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070AD30` (`d_basesNP`), 484 bytes.
pub unsafe fn step_through_8015f7c0_8070ad30() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C8FCusize));
    let global_2 = read_u32(platform::rel(0x8080_5590usize));
    let global_3 = read_f32(platform::rel(0x807C_C8A4usize));
    let global_4 = read_f32(platform::rel(0x807C_C8D4usize));
    let global_5 = read_u32(platform::rel(0x8080_5594usize));
    let global_6 = read_u32(platform::rel(0x8080_5598usize));
    let global_7 = read_u32(platform::rel(0x8080_559Cusize));
    let global_8 = read_u32(platform::rel(0x8080_55A0usize));
    let global_9 = read_u32(platform::rel(0x8080_55A4usize));
    let global_10 = read_u32(platform::rel(0x8080_55A8usize));
    let global_11 = read_u32(platform::rel(0x8080_55ACusize));
    let global_12 = read_u32(platform::rel(0x8080_55B0usize));
    write_f32(platform::rel(0x8082_F4D0usize), global);
    write_f32(platform::rel(0x8082_F4D4usize), global_3);
    write_f32(platform::rel(0x8082_F4D8usize), global_4);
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
    method_call(platform::rel(0x8082_F4E8u32), platform::rel(0x8080_55D8u32), platform::rel(0x8080_55A8u32), global_11, global_10, global_9, global_8, global_7, global_3, global);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F4E8usize), platform::rel(0x8080_561Cu32));
    write_u32(platform::rel(0x8082_F4F4usize), local_44);
    write_u32(platform::rel(0x8082_F4F8usize), local_48);
    write_u32(platform::rel(0x8082_F4FCusize), local_4c);
    write_u32(platform::rel(0x8082_F500usize), local_38);
    write_u32(platform::rel(0x8082_F504usize), local_3c);
    write_u32(platform::rel(0x8082_F508usize), local_40);
    write_u32(platform::rel(0x8082_F50Cusize), local_2c);
    write_u32(platform::rel(0x8082_F510usize), local_30);
    write_u32(platform::rel(0x8082_F514usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F4E8u32), platform::rel(0x8070_AF20u32), platform::rel(0x8082_F4DCu32), local_30, local_2c, local_40, local_3c, local_38);
    let global_13 = read_u32(platform::rel(0x8080_55B4usize));
    let global_14 = read_u32(platform::rel(0x8080_55B8usize));
    let global_15 = read_u32(platform::rel(0x8080_55BCusize));
    let global_16 = read_u32(platform::rel(0x8080_55C0usize));
    let global_17 = read_u32(platform::rel(0x8080_55C4usize));
    let global_18 = read_u32(platform::rel(0x8080_55C8usize));
    let global_19 = read_u32(platform::rel(0x8080_55CCusize));
    let global_20 = read_u32(platform::rel(0x8080_55D0usize));
    let global_21 = read_u32(platform::rel(0x8080_55D4usize));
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
    method_call(platform::rel(0x8082_F528u32), platform::rel(0x8080_55F8u32), platform::rel(0x8080_55CCu32), global_20, global_19, global_18, global_17, global_16);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F528usize), platform::rel(0x8080_561Cu32));
    write_u32(platform::rel(0x8082_F534usize), local_20);
    write_u32(platform::rel(0x8082_F538usize), local_24);
    write_u32(platform::rel(0x8082_F53Cusize), local_28);
    write_u32(platform::rel(0x8082_F540usize), local_14);
    write_u32(platform::rel(0x8082_F544usize), local_18);
    write_u32(platform::rel(0x8082_F548usize), local_1c);
    write_u32(platform::rel(0x8082_F54Cusize), global_13);
    write_u32(platform::rel(0x8082_F550usize), local_c);
    write_u32(platform::rel(0x8082_F554usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_F528u32), platform::rel(0x8070_AF20u32), platform::rel(0x8082_F518u32), local_c, global_13, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070AF80` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8070af80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8070B010` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8070b010(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8070B2C0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8070b2c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070B410` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_8070b7f0_8070b410(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x668, field_ac);
    write_f32(this + 0x66C, field_b0);
    write_f32(this + 0x670, field_b4);
    write_u16(this + 0x794, 0);
    let method_call = platform::guest_fn!(platform::rel(0x8070_B7F0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0, field_ac);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x807C_C9A8usize));
    let global_2 = read_f32(platform::rel(0x807C_C900usize));
    let global_3 = read_f32(platform::rel(0x807C_C9ACusize));
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4_2 = read_f32(this + 0xB4);
    let field_7f8336f8 = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x807C_C908u32))) as usize) as i16 as u32;
    write_u8(this + 0x348, result_2 as u8);
    write_u16(this + 0x102, field_7f8336f8 as u16);
    write_u32(this + 0x628, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0x65C, field_ac_2);
    write_f32(this + 0x660, field_b0_2);
    write_f32(this + 0x664, field_b4_2);
    write_f32(this + 0x62C, field_ac_2);
    write_f32(this + 0x630, field_b0_2);
    write_f32(this + 0x634, field_b4_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_F570u32), platform::rel(0x807C_C908u32), field_b0_2, field_ac_2, global_3, global_2, global);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x1C) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8070_BCE0usize), this as u32);
    call1(platform::rel(0x8070_BDE0usize), this as u32);
    let field_638 = read_f32(this + 0x638);
    let field_63c = read_f32(this + 0x63C);
    let field_640 = read_f32(this + 0x640);
    write_f32(this + 0x644, field_638);
    write_f32(this + 0x648, field_63c);
    write_f32(this + 0x64C, field_640);
    let method_call = platform::guest_fn!(platform::rel(0x8070_B550usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_63c, field_638);
    write_u32(this + 0x620, 1);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070B9B0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_8070be60_8070b9b0(this: usize) -> u32 {
    let field_794 = u32::from(read_u16(this + 0x794));
    if field_794 != 0 {
        write_u16(this + 0x794, field_794.wrapping_sub(1) as u16);
    }
    let field_6e8 = read_f32(this + 0x6E8);
    let global = read_f32(platform::rel(0x807C_C954usize));
    write_f32(this + 0x6E8, (f64::from(field_6e8) * f64::from(global)) as f32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x807C_C918u32), field_6e8);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_2 + 0x28) as usize;
    let result_2 = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result_2 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method_3, result_2, 0x8035_8004);
    if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
        call1(platform::rel(0x8070_BE60usize), this as u32);
    }
    call1(platform::rel(0x8070_C720usize), this as u32);
    1
}

/// Calls `0x8006C9F0`.
///
/// # Original (untabled)
/// - Address: `0x8070BA70` (`d_basesNP`), 96 bytes.
pub unsafe fn call_8006c9f0_8070ba70(this: usize) -> u32 {
    let result = call1(0x8006_C9F0, this as u32);
    if result != 0 {
        let field_38c = u32::from(read_u8(this + 0x38C));
        let global = u32::from(read_u8(0x8042_9CFB));
        if global & ((1u32.checked_shl(field_38c & 63).unwrap_or(0)) & 0xFF) == 0 {
            return 1;
        }
    }
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070BBC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070bbc0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070BBD0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8016a5d0_8070bbd0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_3 = read_u32(object_5c0 + 0x10) as usize;
        call1(method_3, (this + 0x5C0) as u32);
        let object_5f0 = read_u32(this + 0x5F0) as usize;
        let method = read_u32(object_5f0 + 0x10) as usize;
        call1(method, (this + 0x5F0) as u32);
        let object_584 = read_u32(this + 0x584) as usize;
        let method_4 = read_u32(object_584 + 0x10) as usize;
        call1(method_4, (this + 0x584) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x10) as usize;
        call1(method_2, (this + 0x544) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070BC60` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8070bce0_8070bc60(this: usize, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(platform::rel(0x8070_BCE0usize), this as u32);
        let field_638 = read_f32(this + 0x638);
        let field_63c = read_f32(this + 0x63C);
        let field_640 = read_f32(this + 0x640);
        write_f32(this + 0x644, field_638);
        write_f32(this + 0x648, field_63c);
        write_f32(this + 0x64C, field_640);
        let method_call = platform::guest_fn!(platform::rel(0x8070_BDE0usize), fn(u32, f32, f32) -> u32);
        method_call(this as u32, field_63c, field_638);
        call1(0x800B_9120, (this + 0x674) as u32);
    }
    let result_4 = call2(0x8009_5480, this as u32, arg4);
    result_4
}

/// Calls the virtual method in slot `+0x258`.
///
/// # Original (untabled)
/// - Address: `0x8070BF80` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_258_8070bf80(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let field_4 = read_u32(arg5 + 4);
    let method = read_u32(object_60 + 0x258) as usize;
    call2(method, this as u32, field_4);
    1
}

/// Calls the virtual method in slot `+0x3F8`.
///
/// # Original (untabled)
/// - Address: `0x8070BFC0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_3f8_8070bfc0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F8) as usize;
    call3(method, object_4 as u32, arg3, 3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070C000` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_8070c000(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070C140` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_800b8700_8070c140(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C9E4usize));
    let global_2 = read_f32(platform::rel(0x807C_C9E0usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, field_ac);
    let global_3 = read_f32(platform::rel(0x807C_C9E8usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x807C_C900usize));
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
    write_f32(stack + 8, global_3);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global);
    write_f32(stack + 0x30, global_3);
    write_f32(stack + 0x34, global_4);
    write_f32(stack + 0x38, global_4);
    write_f32(stack + 0x3C, global_4);
    write_f32(stack + 0x40, global_4);
    write_f32(stack + 0x44, global_4);
    write_f32(stack + 0x48, global_4);
    write_f32(stack + 0x4C, global_4);
    write_f32(stack + 0x50, global_4);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x807C_C900u32), global_3, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x8068_8820u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070C250` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070c250() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x8070C260` (`d_basesNP`), 192 bytes.
pub unsafe fn call_slot_98_8070c260(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807C_C9F0usize));
    write_u32(stack, global);
    let global_2 = read_u32(platform::rel(0x807C_C9F4usize));
    let global_3 = read_u32(platform::rel(0x807C_C9F8usize));
    let global_4 = read_u32(platform::rel(0x807C_CA00usize));
    let global_5 = read_u32(platform::rel(0x807C_CA04usize));
    let global_6 = read_u32(platform::rel(0x807C_CA08usize));
    let global_7 = read_u32(platform::rel(0x807C_C9FCusize));
    let global_8 = read_u32(platform::rel(0x807C_CA0Cusize));
    write_u32(stack + 0x1C, global_8);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack + 4, global_2);
    let local_25 = u32::from(read_u8(stack + 0x1D));
    write_u32(stack + 8, global_3);
    let local_8 = read_f32(stack);
    write_u32(stack + 0xC, global_7);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    let local_14 = read_f32(stack + 0xC);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_8);
    write_f32(this + 0x418, local_c);
    write_f32(this + 0x41C, local_10);
    write_f32(this + 0x420, local_14);
    write_u32(this + 0x424, global_4);
    write_u32(this + 0x428, global_5);
    write_u32(this + 0x42C, global_6);
    write_u8(this + 0x430, field_348 as u8);
    write_u8(this + 0x431, local_25 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    write_u32(stack + 0x10, global_4);
    let method = read_u32(object_60 + 0x98) as usize;
    write_u32(stack + 0x14, global_5);
    write_u32(stack + 0x18, global_6);
    write_u8(stack + 0x1C, field_348 as u8);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, 1, field_348, global_6, global_5, global_4, global_7, global_3, local_10, local_c, local_8);
    result
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x8070C320` (`d_basesNP`), 20 bytes.
pub unsafe fn query_0_8070c320(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x807C_CA10usize));
    (f64::from(global) * f64::from(field_dc)) as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070CEA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070cea0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070CFF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070cff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070D1E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070d1e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070D780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070d780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070DA30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070da30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070DC60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070dc60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8070E1A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8070e1a0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070E370` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8008c380_8070e370(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_C900usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x11C, global);
    call1(0x8008_C380, (this + 0x148) as u32);
    write_u32(this + 0x360, 1);
    let global_2 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    let result_3 = call4(0x8019_7F00, global_2, 0x56F, stack as u32, 0);
    result_3
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x8070E3F0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_8070e3f0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8070E720` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8070e720(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8070E730` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8070e730(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x8070E740` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_8070e740(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x8070E770` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_8070e770(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8070E7A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8070e7a0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8070E7B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8070e7b0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8070E7C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8070e7c0() -> u32 {
    0
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070E7D0` (`d_basesNP`), 400 bytes.
pub unsafe fn step_through_8016d4b0_8070e7d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x9E8) as u32) != 0 {
            if ((this + 0x9E8) as u32) != 0 {
                write_u32(this + 0x9E8, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x9E8) as u32, 0x8032_9958);
                if ((this + 0x9E8) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x9E8) as u32, 0);
                }
            }
        }
        if ((this + 0x8C0) as u32) != 0 {
            if ((this + 0x8C0) as u32) != 0 {
                write_u32(this + 0x8C0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x8C0) as u32, 0x8032_9958);
                if ((this + 0x8C0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x8C0) as u32, 0);
                }
            }
        }
        if ((this + 0x798) as u32) != 0 {
            if ((this + 0x798) as u32) != 0 {
                write_u32(this + 0x798, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x798) as u32, 0x8032_9958);
                if ((this + 0x798) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x798) as u32, 0);
                }
            }
        }
        call4(0x802D_CA98, (this + 0x6F8) as u32, platform::rel(0x8060_1CD0u32), 0xC, 0xC);
        if ((this + 0x674) as u32) != 0 {
            call1(0x800B_9230, (this + 0x674) as u32);
            if ((this + 0x69C) as u32) != 0 {
                if ((this + 0x69C) as u32) != 0 {
                    if ((this + 0x6B4) as u32) != 0 {
                        call2(0x8015_F9F0, (this + 0x6B4) as u32, 0);
                    }
                }
            }
            call2(0x8006_9060, (this + 0x674) as u32, 0xFFFF_FFFF);
        }
        call2(0x8016_76A0, (this + 0x5F0) as u32, 0xFFFF_FFFF);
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

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8070E960` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8070e960(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8070E970` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8070e970(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8070E980` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8070e980(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8070E990` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8070e990(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8070E9A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8070e9a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8070E9B0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8070e9b0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8070EA10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8070ea10(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8070EA20` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8070ea20(this: usize) -> u32 {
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
/// - Address: `0x8070EA40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8070ea40(this: usize) -> u32 {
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
/// - Address: `0x8070EA60` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8070ea60(this: usize) -> u32 {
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
/// - Address: `0x8070EA80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8070ea80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8070EA90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8070ea90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070EAA0` (`d_basesNP`), 1612 bytes.
pub unsafe fn step_through_8015f7c0_8070eaa0() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_CA4Cusize));
    let global_2 = read_u32(platform::rel(0x8080_5AB8usize));
    let global_3 = read_f32(platform::rel(0x807C_CA50usize));
    let global_4 = read_f32(platform::rel(0x807C_C9CCusize));
    let global_5 = read_u32(platform::rel(0x8080_5ABCusize));
    let global_6 = read_u32(platform::rel(0x8080_5AC0usize));
    let global_7 = read_u32(platform::rel(0x8080_5AC4usize));
    let global_8 = read_u32(platform::rel(0x8080_5AC8usize));
    let global_9 = read_u32(platform::rel(0x8080_5ACCusize));
    let global_10 = read_u32(platform::rel(0x8080_5AD0usize));
    let global_11 = read_u32(platform::rel(0x8080_5AD4usize));
    let global_12 = read_u32(platform::rel(0x8080_5AD8usize));
    write_f32(platform::rel(0x8082_F558usize), global);
    write_f32(platform::rel(0x8082_F55Cusize), global_3);
    write_f32(platform::rel(0x8082_F560usize), global_4);
    write_u32(stack + 0xFC, global_2);
    write_u32(stack + 0x100, global_5);
    write_u32(stack + 0x104, global_6);
    write_u32(stack + 0x108, global_7);
    write_u32(stack + 0x10C, global_8);
    write_u32(stack + 0x110, global_9);
    write_u32(stack + 0x114, global_10);
    write_u32(stack + 0x118, global_11);
    write_u32(stack + 0x11C, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x8082_F570u32), platform::rel(0x8080_5BD8u32), platform::rel(0x8080_5AD0u32), global_11, global_10, global_9, global_8, global_7, global_3, global);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8082_F570usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F57Cusize), local_11c);
    write_u32(platform::rel(0x8082_F580usize), local_120);
    write_u32(platform::rel(0x8082_F584usize), local_124);
    write_u32(platform::rel(0x8082_F588usize), local_110);
    write_u32(platform::rel(0x8082_F58Cusize), local_114);
    write_u32(platform::rel(0x8082_F590usize), local_118);
    write_u32(platform::rel(0x8082_F594usize), local_104);
    write_u32(platform::rel(0x8082_F598usize), local_108);
    write_u32(platform::rel(0x8082_F59Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F570u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F564u32), local_108, local_104, local_118, local_114, local_110);
    let global_13 = read_u32(platform::rel(0x8080_5ADCusize));
    let global_14 = read_u32(platform::rel(0x8080_5AE0usize));
    let global_15 = read_u32(platform::rel(0x8080_5AE4usize));
    let global_16 = read_u32(platform::rel(0x8080_5AE8usize));
    let global_17 = read_u32(platform::rel(0x8080_5AECusize));
    let global_18 = read_u32(platform::rel(0x8080_5AF0usize));
    let global_19 = read_u32(platform::rel(0x8080_5AF4usize));
    let global_20 = read_u32(platform::rel(0x8080_5AF8usize));
    let global_21 = read_u32(platform::rel(0x8080_5AFCusize));
    write_u32(stack + 0xD8, global_13);
    write_u32(stack + 0xDC, global_14);
    write_u32(stack + 0xE0, global_15);
    write_u32(stack + 0xE4, global_16);
    write_u32(stack + 0xE8, global_17);
    write_u32(stack + 0xEC, global_18);
    write_u32(stack + 0xF0, global_19);
    write_u32(stack + 0xF4, global_20);
    write_u32(stack + 0xF8, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F5B0u32), platform::rel(0x8080_5C00u32), platform::rel(0x8080_5AF4u32), global_20, global_19, global_18, global_17, global_16);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_F5B0usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F5BCusize), local_f8);
    write_u32(platform::rel(0x8082_F5C0usize), local_fc);
    write_u32(platform::rel(0x8082_F5C4usize), local_100);
    write_u32(platform::rel(0x8082_F5C8usize), local_ec);
    write_u32(platform::rel(0x8082_F5CCusize), local_f0);
    write_u32(platform::rel(0x8082_F5D0usize), local_f4);
    write_u32(platform::rel(0x8082_F5D4usize), local_e0);
    write_u32(platform::rel(0x8082_F5D8usize), local_e4);
    write_u32(platform::rel(0x8082_F5DCusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F5B0u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F5A0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_22 = read_u32(platform::rel(0x8080_5B00usize));
    let global_23 = read_u32(platform::rel(0x8080_5B04usize));
    let global_24 = read_u32(platform::rel(0x8080_5B08usize));
    let global_25 = read_u32(platform::rel(0x8080_5B0Cusize));
    let global_26 = read_u32(platform::rel(0x8080_5B10usize));
    let global_27 = read_u32(platform::rel(0x8080_5B14usize));
    let global_28 = read_u32(platform::rel(0x8080_5B18usize));
    let global_29 = read_u32(platform::rel(0x8080_5B1Cusize));
    let global_30 = read_u32(platform::rel(0x8080_5B20usize));
    write_u32(stack + 0xB4, global_22);
    write_u32(stack + 0xB8, global_23);
    write_u32(stack + 0xBC, global_24);
    write_u32(stack + 0xC0, global_25);
    write_u32(stack + 0xC4, global_26);
    write_u32(stack + 0xC8, global_27);
    write_u32(stack + 0xCC, global_28);
    write_u32(stack + 0xD0, global_29);
    write_u32(stack + 0xD4, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F5F0u32), platform::rel(0x8080_5C20u32), platform::rel(0x8080_5B18u32), global_29, global_28, global_27, global_26, global_25);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_F5F0usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F5FCusize), local_d4);
    write_u32(platform::rel(0x8082_F600usize), local_d8);
    write_u32(platform::rel(0x8082_F604usize), local_dc);
    write_u32(platform::rel(0x8082_F608usize), local_c8);
    write_u32(platform::rel(0x8082_F60Cusize), local_cc);
    write_u32(platform::rel(0x8082_F610usize), local_d0);
    write_u32(platform::rel(0x8082_F614usize), local_bc);
    write_u32(platform::rel(0x8082_F618usize), local_c0);
    write_u32(platform::rel(0x8082_F61Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F5F0u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F5E0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_31 = read_u32(platform::rel(0x8080_5B24usize));
    let global_32 = read_u32(platform::rel(0x8080_5B28usize));
    let global_33 = read_u32(platform::rel(0x8080_5B2Cusize));
    let global_34 = read_u32(platform::rel(0x8080_5B30usize));
    let global_35 = read_u32(platform::rel(0x8080_5B34usize));
    let global_36 = read_u32(platform::rel(0x8080_5B38usize));
    let global_37 = read_u32(platform::rel(0x8080_5B3Cusize));
    let global_38 = read_u32(platform::rel(0x8080_5B40usize));
    let global_39 = read_u32(platform::rel(0x8080_5B44usize));
    write_u32(stack + 0x90, global_31);
    write_u32(stack + 0x94, global_32);
    write_u32(stack + 0x98, global_33);
    write_u32(stack + 0x9C, global_34);
    write_u32(stack + 0xA0, global_35);
    write_u32(stack + 0xA4, global_36);
    write_u32(stack + 0xA8, global_37);
    write_u32(stack + 0xAC, global_38);
    write_u32(stack + 0xB0, global_39);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F630u32), platform::rel(0x8080_5C48u32), platform::rel(0x8080_5B3Cu32), global_38, global_37, global_36, global_35, global_34);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_F630usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F63Cusize), local_b0);
    write_u32(platform::rel(0x8082_F640usize), local_b4);
    write_u32(platform::rel(0x8082_F644usize), local_b8);
    write_u32(platform::rel(0x8082_F648usize), local_a4);
    write_u32(platform::rel(0x8082_F64Cusize), local_a8);
    write_u32(platform::rel(0x8082_F650usize), local_ac);
    write_u32(platform::rel(0x8082_F654usize), local_98);
    write_u32(platform::rel(0x8082_F658usize), local_9c);
    write_u32(platform::rel(0x8082_F65Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F630u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F620u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_40 = read_u32(platform::rel(0x8080_5B48usize));
    let global_41 = read_u32(platform::rel(0x8080_5B4Cusize));
    let global_42 = read_u32(platform::rel(0x8080_5B50usize));
    let global_43 = read_u32(platform::rel(0x8080_5B54usize));
    let global_44 = read_u32(platform::rel(0x8080_5B58usize));
    let global_45 = read_u32(platform::rel(0x8080_5B5Cusize));
    let global_46 = read_u32(platform::rel(0x8080_5B60usize));
    let global_47 = read_u32(platform::rel(0x8080_5B64usize));
    let global_48 = read_u32(platform::rel(0x8080_5B68usize));
    write_u32(stack + 0x6C, global_40);
    write_u32(stack + 0x70, global_41);
    write_u32(stack + 0x74, global_42);
    write_u32(stack + 0x78, global_43);
    write_u32(stack + 0x7C, global_44);
    write_u32(stack + 0x80, global_45);
    write_u32(stack + 0x84, global_46);
    write_u32(stack + 0x88, global_47);
    write_u32(stack + 0x8C, global_48);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F670u32), platform::rel(0x8080_5C6Cu32), platform::rel(0x8080_5B60u32), global_47, global_46, global_45, global_44, global_43);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_F670usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F67Cusize), local_8c);
    write_u32(platform::rel(0x8082_F680usize), local_90);
    write_u32(platform::rel(0x8082_F684usize), local_94);
    write_u32(platform::rel(0x8082_F688usize), local_80);
    write_u32(platform::rel(0x8082_F68Cusize), local_84);
    write_u32(platform::rel(0x8082_F690usize), local_88);
    write_u32(platform::rel(0x8082_F694usize), local_74);
    write_u32(platform::rel(0x8082_F698usize), local_78);
    write_u32(platform::rel(0x8082_F69Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F670u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F660u32), local_78, local_74, local_88, local_84, local_80);
    let global_49 = read_u32(platform::rel(0x8080_5B6Cusize));
    let global_50 = read_u32(platform::rel(0x8080_5B70usize));
    let global_51 = read_u32(platform::rel(0x8080_5B74usize));
    let global_52 = read_u32(platform::rel(0x8080_5B78usize));
    let global_53 = read_u32(platform::rel(0x8080_5B7Cusize));
    let global_54 = read_u32(platform::rel(0x8080_5B80usize));
    let global_55 = read_u32(platform::rel(0x8080_5B84usize));
    let global_56 = read_u32(platform::rel(0x8080_5B88usize));
    let global_57 = read_u32(platform::rel(0x8080_5B8Cusize));
    write_u32(stack + 0x48, global_49);
    write_u32(stack + 0x4C, global_50);
    write_u32(stack + 0x50, global_51);
    write_u32(stack + 0x54, global_52);
    write_u32(stack + 0x58, global_53);
    write_u32(stack + 0x5C, global_54);
    write_u32(stack + 0x60, global_55);
    write_u32(stack + 0x64, global_56);
    write_u32(stack + 0x68, global_57);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F6B0u32), platform::rel(0x8080_5C94u32), platform::rel(0x8080_5B84u32), global_56, global_55, global_54, global_53, global_52);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_F6B0usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F6BCusize), local_68);
    write_u32(platform::rel(0x8082_F6C0usize), local_6c);
    write_u32(platform::rel(0x8082_F6C4usize), local_70);
    write_u32(platform::rel(0x8082_F6C8usize), local_5c);
    write_u32(platform::rel(0x8082_F6CCusize), local_60);
    write_u32(platform::rel(0x8082_F6D0usize), local_64);
    write_u32(platform::rel(0x8082_F6D4usize), local_50);
    write_u32(platform::rel(0x8082_F6D8usize), local_54);
    write_u32(platform::rel(0x8082_F6DCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F6B0u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F6A0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_58 = read_u32(platform::rel(0x8080_5B90usize));
    let global_59 = read_u32(platform::rel(0x8080_5B94usize));
    let global_60 = read_u32(platform::rel(0x8080_5B98usize));
    let global_61 = read_u32(platform::rel(0x8080_5B9Cusize));
    let global_62 = read_u32(platform::rel(0x8080_5BA0usize));
    let global_63 = read_u32(platform::rel(0x8080_5BA4usize));
    let global_64 = read_u32(platform::rel(0x8080_5BA8usize));
    let global_65 = read_u32(platform::rel(0x8080_5BACusize));
    let global_66 = read_u32(platform::rel(0x8080_5BB0usize));
    write_u32(stack + 0x24, global_58);
    write_u32(stack + 0x28, global_59);
    write_u32(stack + 0x2C, global_60);
    write_u32(stack + 0x30, global_61);
    write_u32(stack + 0x34, global_62);
    write_u32(stack + 0x38, global_63);
    write_u32(stack + 0x3C, global_64);
    write_u32(stack + 0x40, global_65);
    write_u32(stack + 0x44, global_66);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F6F0u32), platform::rel(0x8080_5CC0u32), platform::rel(0x8080_5BA8u32), global_65, global_64, global_63, global_62, global_61);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F6F0usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F6FCusize), local_44);
    write_u32(platform::rel(0x8082_F700usize), local_48);
    write_u32(platform::rel(0x8082_F704usize), local_4c);
    write_u32(platform::rel(0x8082_F708usize), local_38);
    write_u32(platform::rel(0x8082_F70Cusize), local_3c);
    write_u32(platform::rel(0x8082_F710usize), local_40);
    write_u32(platform::rel(0x8082_F714usize), local_2c);
    write_u32(platform::rel(0x8082_F718usize), local_30);
    write_u32(platform::rel(0x8082_F71Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F6F0u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F6E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_67 = read_u32(platform::rel(0x8080_5BB4usize));
    let global_68 = read_u32(platform::rel(0x8080_5BB8usize));
    let global_69 = read_u32(platform::rel(0x8080_5BBCusize));
    let global_70 = read_u32(platform::rel(0x8080_5BC0usize));
    let global_71 = read_u32(platform::rel(0x8080_5BC4usize));
    let global_72 = read_u32(platform::rel(0x8080_5BC8usize));
    let global_73 = read_u32(platform::rel(0x8080_5BCCusize));
    let global_74 = read_u32(platform::rel(0x8080_5BD0usize));
    let global_75 = read_u32(platform::rel(0x8080_5BD4usize));
    write_u32(stack, global_67);
    write_u32(stack + 4, global_68);
    write_u32(stack + 8, global_69);
    write_u32(stack + 0xC, global_70);
    write_u32(stack + 0x10, global_71);
    write_u32(stack + 0x14, global_72);
    write_u32(stack + 0x18, global_73);
    write_u32(stack + 0x1C, global_74);
    write_u32(stack + 0x20, global_75);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F730u32), platform::rel(0x8080_5CE0u32), platform::rel(0x8080_5BCCu32), global_74, global_73, global_72, global_71, global_70);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F730usize), platform::rel(0x8080_5D04u32));
    write_u32(platform::rel(0x8082_F73Cusize), local_20);
    write_u32(platform::rel(0x8082_F740usize), local_24);
    write_u32(platform::rel(0x8082_F744usize), local_28);
    write_u32(platform::rel(0x8082_F748usize), local_14);
    write_u32(platform::rel(0x8082_F74Cusize), local_18);
    write_u32(platform::rel(0x8082_F750usize), local_1c);
    write_u32(platform::rel(0x8082_F754usize), global_67);
    write_u32(platform::rel(0x8082_F758usize), local_c);
    write_u32(platform::rel(0x8082_F75Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x8082_F730u32), platform::rel(0x8070_F0F0u32), platform::rel(0x8082_F720u32), local_c, global_67, local_1c, local_18, local_14);
    result_16
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8070F150` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8070f150(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8070F1E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8070f1e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80710010` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_virtual_80710010(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x8082_F848u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x14) as usize;
        call1(method_2, (this + 0x544) as u32);
    }
    1
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80710090` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80710090(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x807100A0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8007f950_807100a0(arg3: u32) -> u32 {
    let result = call1(0x8007_F950, arg3.wrapping_add(0x5B0));
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807100B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807100b0() -> u32 {
    1
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807100C0` (`d_basesNP`), 40 bytes.
pub unsafe fn test_state_807100c0(this: usize) -> u32 {
    let field_694 = read_u32(this + 0x694);
    let global = read_u32(platform::rel(0x8080_5EA0usize));
    if (field_694 as i32) >= (global as i32) {
        return 0;
    }
    let object_7b0 = read_u32(this + 0x7B0) as usize;
    let field_8 = read_u32(object_7b0 + 8);
    field_8
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807100F0` (`d_basesNP`), 40 bytes.
pub unsafe fn test_state_807100f0(this: usize) -> u32 {
    let field_694 = read_u32(this + 0x694);
    let global = read_u32(platform::rel(0x8080_5EA0usize));
    if (field_694 as i32) >= (global as i32) {
        return 0;
    }
    let object_7b0 = read_u32(this + 0x7B0) as usize;
    let field_c = read_u32(object_7b0 + 0xC);
    field_c
}

/// Returns one of its arguments, adjusted.
///
/// # Original (untabled)
/// - Address: `0x807103C0` (`d_basesNP`), 12 bytes.
pub unsafe fn pass_through_807103c0(_arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    arg5.leading_zeros() >> 5
}

/// Stores to `+0x1610`.
///
/// # Original (untabled)
/// - Address: `0x80710500` (`d_basesNP`), 8 bytes.
pub unsafe fn set_1610_80710500(this: usize, value1: f32) {
    write_f32(this + 0x1610, value1);
}

/// Reads the field at `+0x1610`.
///
/// # Original (untabled)
/// - Address: `0x80710510` (`d_basesNP`), 8 bytes.
pub unsafe fn get_1610_80710510(this: usize) -> f32 {
    let field_1610 = read_f32(this + 0x1610);
    field_1610
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80710680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80710680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80711260` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80711260() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80711520` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80711520(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_F848u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80711540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80711540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807116A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807116a0() {
}

/// Writes fixed values, starting at `+0x1614`.
///
/// # Original (untabled)
/// - Address: `0x807116B0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_1614_807116b0(this: usize) {
    write_u32(this + 0x1614, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807117A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807117a0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807117B0` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_802dca98_807117b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xA00), platform::rel(0x8064_1E50u32), 0x114, 0xB);
        call4(0x802D_CA98, arg3.wrapping_add(0x8D4), platform::rel(0x8060_C0F0u32), 0x128, 1);
        call4(0x802D_CA98, arg3.wrapping_add(0x7C0), platform::rel(0x8064_1E50u32), 0x114, 1);
        call2(0x8007_F810, arg3.wrapping_add(0x5B0), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80711890` (`d_basesNP`), 1148 bytes.
pub unsafe fn step_through_8015f7c0_80711890() -> u32 {
    // The original's frame of 0xf0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 58]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_u32(platform::rel(0x8080_6968usize));
    let global_3 = read_u32(platform::rel(0x8080_696Cusize));
    let global_4 = read_u32(platform::rel(0x8080_6970usize));
    let global_5 = read_f32(0x8037_7DD0);
    let global_6 = read_f32(0x8037_7DCC);
    let global_7 = read_u32(platform::rel(0x8080_6974usize));
    let global_8 = read_u32(platform::rel(0x8080_6978usize));
    let global_9 = read_u32(platform::rel(0x8080_697Cusize));
    let global_10 = read_u32(platform::rel(0x8080_6980usize));
    let global_11 = read_u32(platform::rel(0x8080_6984usize));
    let global_12 = read_u32(platform::rel(0x8080_6988usize));
    write_f32(platform::rel(0x8082_F760usize), global);
    write_f32(platform::rel(0x8082_F764usize), global_6);
    write_f32(platform::rel(0x8082_F768usize), global_5);
    write_u32(stack + 0xA8, global_2);
    write_u32(stack + 0xAC, global_3);
    write_u32(stack + 0xB0, global_4);
    write_u32(stack + 0xB4, global_7);
    write_u32(stack + 0xB8, global_8);
    write_u32(stack + 0xBC, global_9);
    write_u32(stack + 0xC0, global_10);
    write_u32(stack + 0xC4, global_11);
    write_u32(stack + 0xC8, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x8082_F788u32), platform::rel(0x8080_6A1Cu32), platform::rel(0x8080_6980u32), global_11, global_10, global_9, global_8, global_7, global_6, global);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    write_u32(platform::rel(0x8082_F788usize), platform::rel(0x8080_6AB4u32));
    write_u32(platform::rel(0x8082_F794usize), local_c8);
    write_u32(platform::rel(0x8082_F798usize), local_cc);
    write_u32(platform::rel(0x8082_F79Cusize), local_d0);
    write_u32(platform::rel(0x8082_F7A0usize), local_bc);
    write_u32(platform::rel(0x8082_F7A4usize), local_c0);
    write_u32(platform::rel(0x8082_F7A8usize), local_c4);
    write_u32(platform::rel(0x8082_F7ACusize), local_b0);
    write_u32(platform::rel(0x8082_F7B0usize), local_b4);
    write_u32(platform::rel(0x8082_F7B4usize), local_b8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F788u32), platform::rel(0x8071_1D10u32), platform::rel(0x8082_F77Cu32), local_b4, local_b0, local_c4, local_c0, local_bc);
    let global_13 = read_u32(platform::rel(0x8080_698Cusize));
    let global_14 = read_u32(platform::rel(0x8080_6990usize));
    let global_15 = read_u32(platform::rel(0x8080_6994usize));
    let global_16 = read_u32(platform::rel(0x8080_6998usize));
    let global_17 = read_u32(platform::rel(0x8080_699Cusize));
    let global_18 = read_u32(platform::rel(0x8080_69A0usize));
    let global_19 = read_u32(platform::rel(0x8080_69A4usize));
    let global_20 = read_u32(platform::rel(0x8080_69A8usize));
    let global_21 = read_u32(platform::rel(0x8080_69ACusize));
    write_u32(stack + 0x84, global_13);
    write_u32(stack + 0x88, global_14);
    write_u32(stack + 0x8C, global_15);
    write_u32(stack + 0x90, global_16);
    write_u32(stack + 0x94, global_17);
    write_u32(stack + 0x98, global_18);
    write_u32(stack + 0x9C, global_19);
    write_u32(stack + 0xA0, global_20);
    write_u32(stack + 0xA4, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F7C8u32), platform::rel(0x8080_6A38u32), platform::rel(0x8080_69A4u32), global_20, global_19, global_18, global_17, global_16);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    write_u32(platform::rel(0x8082_F7C8usize), platform::rel(0x8080_6AB4u32));
    write_u32(platform::rel(0x8082_F7D4usize), local_a4);
    write_u32(platform::rel(0x8082_F7D8usize), local_a8);
    write_u32(platform::rel(0x8082_F7DCusize), local_ac);
    write_u32(platform::rel(0x8082_F7E0usize), local_98);
    write_u32(platform::rel(0x8082_F7E4usize), local_9c);
    write_u32(platform::rel(0x8082_F7E8usize), local_a0);
    write_u32(platform::rel(0x8082_F7ECusize), local_8c);
    write_u32(platform::rel(0x8082_F7F0usize), local_90);
    write_u32(platform::rel(0x8082_F7F4usize), local_94);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F7C8u32), platform::rel(0x8071_1D10u32), platform::rel(0x8082_F7B8u32), local_90, local_8c, local_a0, local_9c, local_98);
    let global_22 = read_u32(platform::rel(0x8080_69B0usize));
    let global_23 = read_u32(platform::rel(0x8080_69B4usize));
    let global_24 = read_u32(platform::rel(0x8080_69B8usize));
    let global_25 = read_u32(platform::rel(0x8080_69BCusize));
    let global_26 = read_u32(platform::rel(0x8080_69C0usize));
    let global_27 = read_u32(platform::rel(0x8080_69C4usize));
    let global_28 = read_u32(platform::rel(0x8080_69C8usize));
    let global_29 = read_u32(platform::rel(0x8080_69CCusize));
    let global_30 = read_u32(platform::rel(0x8080_69D0usize));
    write_u32(stack + 0x60, global_22);
    write_u32(stack + 0x64, global_23);
    write_u32(stack + 0x68, global_24);
    write_u32(stack + 0x6C, global_25);
    write_u32(stack + 0x70, global_26);
    write_u32(stack + 0x74, global_27);
    write_u32(stack + 0x78, global_28);
    write_u32(stack + 0x7C, global_29);
    write_u32(stack + 0x80, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F808u32), platform::rel(0x8080_6A58u32), platform::rel(0x8080_69C8u32), global_29, global_28, global_27, global_26, global_25);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    write_u32(platform::rel(0x8082_F808usize), platform::rel(0x8080_6AB4u32));
    write_u32(platform::rel(0x8082_F814usize), local_80);
    write_u32(platform::rel(0x8082_F818usize), local_84);
    write_u32(platform::rel(0x8082_F81Cusize), local_88);
    write_u32(platform::rel(0x8082_F820usize), local_74);
    write_u32(platform::rel(0x8082_F824usize), local_78);
    write_u32(platform::rel(0x8082_F828usize), local_7c);
    write_u32(platform::rel(0x8082_F82Cusize), local_68);
    write_u32(platform::rel(0x8082_F830usize), local_6c);
    write_u32(platform::rel(0x8082_F834usize), local_70);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F808u32), platform::rel(0x8071_1D10u32), platform::rel(0x8082_F7F8u32), local_6c, local_68, local_7c, local_78, local_74);
    let global_31 = read_u32(platform::rel(0x8080_69D4usize));
    let global_32 = read_u32(platform::rel(0x8080_69D8usize));
    let global_33 = read_u32(platform::rel(0x8080_69DCusize));
    let global_34 = read_u32(platform::rel(0x8080_69E0usize));
    let global_35 = read_u32(platform::rel(0x8080_69E4usize));
    let global_36 = read_u32(platform::rel(0x8080_69E8usize));
    let global_37 = read_u32(platform::rel(0x8080_69ECusize));
    let global_38 = read_u32(platform::rel(0x8080_69F0usize));
    let global_39 = read_u32(platform::rel(0x8080_69F4usize));
    write_u32(stack + 0x3C, global_31);
    write_u32(stack + 0x40, global_32);
    write_u32(stack + 0x44, global_33);
    write_u32(stack + 0x48, global_34);
    write_u32(stack + 0x4C, global_35);
    write_u32(stack + 0x50, global_36);
    write_u32(stack + 0x54, global_37);
    write_u32(stack + 0x58, global_38);
    write_u32(stack + 0x5C, global_39);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F848u32), platform::rel(0x8080_6A78u32), platform::rel(0x8080_69ECu32), global_38, global_37, global_36, global_35, global_34);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    write_u32(platform::rel(0x8082_F848usize), platform::rel(0x8080_6AB4u32));
    write_u32(platform::rel(0x8082_F854usize), local_5c);
    write_u32(platform::rel(0x8082_F858usize), local_60);
    write_u32(platform::rel(0x8082_F85Cusize), local_64);
    write_u32(platform::rel(0x8082_F860usize), local_50);
    write_u32(platform::rel(0x8082_F864usize), local_54);
    write_u32(platform::rel(0x8082_F868usize), local_58);
    write_u32(platform::rel(0x8082_F86Cusize), local_44);
    write_u32(platform::rel(0x8082_F870usize), local_48);
    write_u32(platform::rel(0x8082_F874usize), local_4c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F848u32), platform::rel(0x8071_1D10u32), platform::rel(0x8082_F838u32), local_48, local_44, local_58, local_54, local_50);
    let global_40 = read_u32(platform::rel(0x8080_69F8usize));
    let global_41 = read_u32(platform::rel(0x8080_69FCusize));
    let global_42 = read_u32(platform::rel(0x8080_6A00usize));
    let global_43 = read_u32(platform::rel(0x8080_6A04usize));
    let global_44 = read_u32(platform::rel(0x8080_6A08usize));
    let global_45 = read_u32(platform::rel(0x8080_6A0Cusize));
    let global_46 = read_u32(platform::rel(0x8080_6A10usize));
    let global_47 = read_u32(platform::rel(0x8080_6A14usize));
    let global_48 = read_u32(platform::rel(0x8080_6A18usize));
    write_u32(stack + 0x18, global_40);
    write_u32(stack + 0x1C, global_41);
    write_u32(stack + 0x20, global_42);
    write_u32(stack + 0x24, global_43);
    write_u32(stack + 0x28, global_44);
    write_u32(stack + 0x2C, global_45);
    write_u32(stack + 0x30, global_46);
    write_u32(stack + 0x34, global_47);
    write_u32(stack + 0x38, global_48);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F888u32), platform::rel(0x8080_6A94u32), platform::rel(0x8080_6A10u32), global_47, global_46, global_45, global_44, global_43);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    write_u32(platform::rel(0x8082_F888usize), platform::rel(0x8080_6AB4u32));
    write_u32(platform::rel(0x8082_F894usize), local_38);
    write_u32(platform::rel(0x8082_F898usize), local_3c);
    write_u32(platform::rel(0x8082_F89Cusize), local_40);
    write_u32(platform::rel(0x8082_F8A0usize), local_2c);
    write_u32(platform::rel(0x8082_F8A4usize), local_30);
    write_u32(platform::rel(0x8082_F8A8usize), local_34);
    write_u32(platform::rel(0x8082_F8ACusize), local_20);
    write_u32(platform::rel(0x8082_F8B0usize), local_24);
    write_u32(platform::rel(0x8082_F8B4usize), local_28);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8082_F888u32), platform::rel(0x8071_1D10u32), platform::rel(0x8082_F878u32), local_24, local_20, local_34, local_30, local_2c);
    let global_49 = u32::from(read_u8(platform::rel(0x8082_F8B8usize)));
    let chosen: u32;
    if (global_49 as i8 as u32) == 0 {
        let global_50 = read_f32(platform::rel(0x807C_CA7Cusize));
        let global_51 = read_f32(platform::rel(0x807C_CAB4usize));
        let global_52 = read_f32(platform::rel(0x807C_CAB8usize));
        let global_53 = read_f32(platform::rel(0x807C_CABCusize));
        let global_54 = read_f32(platform::rel(0x807C_CAC0usize));
        write_f32(stack + 0x10, global_51);
        write_f32(stack + 0x14, global_50);
        write_f32(platform::rel(0x8080_63B0usize), global_51);
        write_f32(platform::rel(0x8080_63B4usize), global_50);
        write_f32(stack + 8, global_52);
        write_f32(stack + 0xC, global_53);
        write_f32(platform::rel(0x8080_63C8usize), global_52);
        write_f32(platform::rel(0x8080_63CCusize), global_53);
        write_f32(stack, global_54);
        write_f32(stack + 4, global_50);
        write_f32(platform::rel(0x8080_63D0usize), global_54);
        write_f32(platform::rel(0x8080_63D4usize), global_50);
        write_u8(platform::rel(0x8082_F8B8usize), 1);
        chosen = platform::rel(0x8080_5EA0u32);
    } else {
        chosen = result_10;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80711D70` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80711d70(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80711E00` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80711e00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80712520` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_80064f50_80712520(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_64c = u32::from(read_u8(this + 0x64C));
        let field_7f833528 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAD8u32))) as usize) as i16 as u32;
        let field_7f833524 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CADCu32))) as usize) as i16 as u32;
        let field_7f833520 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAE0u32))) as usize) as i16 as u32;
        let field_7f83351c = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAE4u32))) as usize) as i16 as u32;
        let field_7f833518 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAE8u32))) as usize) as i16 as u32;
        let field_7f833514 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAECu32))) as usize) as i16 as u32;
        let field_7f833510 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAF0u32))) as usize) as i16 as u32;
        let field_7f83350c = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAF4u32))) as usize) as i16 as u32;
        let field_7f833508 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAF8u32))) as usize) as i16 as u32;
        let field_7f833504 = read_u16(((field_64c << 1).wrapping_add(platform::rel(0x807C_CAFCu32))) as usize) as i16 as u32;
        write_u16(this + 0x632, field_7f833528 as u16);
        write_u16(this + 0x628, field_7f833524 as u16);
        write_u16(this + 0x62A, field_7f833520 as u16);
        write_u16(this + 0x62E, field_7f83351c as u16);
        write_u16(this + 0x630, field_7f833518 as u16);
        write_u16(this + 0x646, field_7f833514 as u16);
        write_u16(this + 0x63C, field_7f833510 as u16);
        write_u16(this + 0x63E, field_7f83350c as u16);
        write_u16(this + 0x642, field_7f833508 as u16);
        write_u16(this + 0x644, field_7f833504 as u16);
        let method_call = platform::guest_fn!(platform::rel(0x8071_2130usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
        let result_2 = method_call(this as u32, field_7f833508, field_7f83350c, field_7f833510, field_7f833514, field_7f833518, field_7f83351c, field_7f833520);
        let field_64d = u32::from(read_u8(this + 0x64D));
        if result_2 != field_64d {
            let field_632 = read_u16(this + 0x632) as i16 as u32;
            let field_646 = read_u16(this + 0x646) as i16 as u32;
            write_u16(this + 0x624, field_632 as u16);
            write_u16(this + 0x638, field_646 as u16);
        }
        write_u8(this + 0x64D, result_2 as u8);
        call1(0x800D_F890, (this + 0x624) as u32);
        call1(0x800D_F890, (this + 0x638) as u32);
        call1(platform::rel(0x8071_2080usize), this as u32);
    }
    1
}

/// Calls `0x807120E0`.
///
/// # Original (untabled)
/// - Address: `0x80712690` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_807120e0_80712690(arg3: u32) -> u32 {
    call1(platform::rel(0x8071_20E0usize), arg3);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807126C0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_802dca98_807126c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x504), platform::rel(0x8066_91D0u32), 0x60, 3);
        if arg3.wrapping_add(0x3B4) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x480), 0x8016_6A70, 0x2C, 3);
            if arg3.wrapping_add(0x3B4) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 3);
            }
        }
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
/// - Address: `0x80712790` (`d_basesNP`), 224 bytes.
pub unsafe fn create_80712790() -> u32 {
    let result = call1(0x8016_28C0, 0x810);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_6D48u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x8080_6D48u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5C8), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x5E8));
        call5(0x802D_C9A0, result.wrapping_add(0x6E4), platform::rel(0x8060_F590u32), platform::rel(0x8060_C0F0u32), 0x128, 1);
    }
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80712EB0` (`d_basesNP`), 316 bytes.
pub unsafe fn step_through_8007fda0_80712eb0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x10) as usize;
    call1(method_3, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x5E8) as u32);
    call1(platform::rel(0x8071_2FF0usize), this as u32);
    let field_6dc = read_f32(this + 0x6DC);
    let global = read_f32(platform::rel(0x807C_CB80usize));
    if field_6dc > global {
        let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, f32) -> u32);
        method_call((stack + 0xC) as u32, this as u32, field_6dc);
        call2(0x8006_CED0, stack as u32, this as u32);
        let local_c = read_f32(stack + 4);
        let local_14 = read_f32(stack + 0xC);
        let global_2 = read_f32(platform::rel(0x807C_CB90usize));
        write_f32(stack + 0x24, local_14);
        let global_3 = read_f32(platform::rel(0x807C_CB78usize));
        write_f32(stack + 0x28, local_c);
        let global_4 = read_f32(platform::rel(0x807C_CB70usize));
        write_f32(stack + 0x2C, global_2);
        let field_31c = read_f32(this + 0x31C);
        let field_318 = read_f32(this + 0x318);
        write_f32(stack + 0x20, global_4);
        write_f32(stack + 0x18, (f64::from(global_3) * f64::from(field_318)) as f32);
        write_f32(stack + 0x1C, (f64::from(global_3) * f64::from(field_31c)) as f32);
        let object_6e4 = read_u32(this + 0x6E4) as usize;
        let method_2 = read_u32(object_6e4 + 0xA0) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x6E4) as u32, platform::rel(0x8080_6D28u32), 0, (stack + 0x24) as u32, 0, 0, (f64::from(global_3) * f64::from(field_318)) as f32, (f64::from(global_3) * f64::from(field_31c)) as f32, field_318);
        let object_6e4_2 = read_u32(this + 0x6E4) as usize;
        let method_4 = read_u32(object_6e4_2 + 0x74) as usize;
        call4(method_4, (this + 0x6E4) as u32, (stack + 0x18) as u32, 0, 3);
        let object_6e4_3 = read_u32(this + 0x6E4) as usize;
        let field_6dc_2 = read_f32(this + 0x6DC);
        let global_5 = read_f32(platform::rel(0x807C_CC04usize));
        let method = read_u32(object_6e4_3 + 0x2C) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x6E4) as u32, 3, platform::rel(0x807C_CBA4u32), (f64::from(field_6dc_2) * f64::from(global_5)) as f32);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80713130` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80713130(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80095480`.
///
/// # Original (untabled)
/// - Address: `0x80713160` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80095480_80713160(arg3: u32) -> u32 {
    let result = call1(0x8009_5480, arg3);
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80713170` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80713170(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x5E8));
    1
}

/// Stores to `+0x6DC`.
///
/// # Original (untabled)
/// - Address: `0x807131A0` (`d_basesNP`), 8 bytes.
pub unsafe fn set_6dc_807131a0(this: usize, value1: f32) {
    write_f32(this + 0x6DC, value1);
}

/// Reads the field at `+0x6DC`.
///
/// # Original (untabled)
/// - Address: `0x807131B0` (`d_basesNP`), 8 bytes.
pub unsafe fn get_6dc_807131b0(this: usize) -> f32 {
    let field_6dc = read_f32(this + 0x6DC);
    field_6dc
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80713350` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_800d8960_80713350(this: usize) -> u32 {
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x14) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    let pointer = read_u32(0x8042_A008) as usize;
    let field_38 = u32::from(read_u8(pointer + 0x38));
    if field_38 == 0 {
        let field_6dc = read_f32(this + 0x6DC);
        let global = read_f32(platform::rel(0x807C_CBA0usize));
        if field_6dc >= global {
            let method_call = platform::guest_fn!(0x800D_8960, fn(u32, u32, u32, u32, f32) -> u32);
            method_call(pointer as u32, 4, 1, 0, field_6dc);
        }
    }
    let global_2 = read_u32(platform::rel(0x8082_F8CCusize));
    let chosen: u32;
    if global_2 == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method, this as u32, platform::rel(0x8082_F91Cu32));
        chosen = result_3;
    } else {
        chosen = platform::rel(0x8083_0000u32);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80713400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80713400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807138B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807138b0() {
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x807138C0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_801680e0_807138c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_CB70usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_CB80usize));
    write_f32(this + 0x6D8, global_2);
    platform::rel(0x807D_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80713A60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80713a60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80713C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80713c80() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80713C90` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_802dca98_80713c90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x6E4), platform::rel(0x8060_C0F0u32), 0x128, 1);
        call2(0x8007_F810, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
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

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80713D50` (`d_basesNP`), 924 bytes.
pub unsafe fn step_through_80712870_80713d50() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_7010usize));
    let global_2 = read_f32(0x8037_7DC8);
    let global_3 = read_u32(platform::rel(0x8080_7014usize));
    let global_4 = read_u32(platform::rel(0x8080_7018usize));
    let global_5 = read_f32(0x8037_7DD0);
    let global_6 = read_f32(0x8037_7DCC);
    let global_7 = read_u32(platform::rel(0x8080_701Cusize));
    let global_8 = read_u32(platform::rel(0x8080_7020usize));
    let global_9 = read_u32(platform::rel(0x8080_7024usize));
    let global_10 = read_u32(platform::rel(0x8080_7028usize));
    let global_11 = read_u32(platform::rel(0x8080_702Cusize));
    let global_12 = read_u32(platform::rel(0x8080_7030usize));
    write_f32(platform::rel(0x8082_F8C0usize), global_2);
    write_f32(platform::rel(0x8082_F8C4usize), global_6);
    write_f32(platform::rel(0x8082_F8C8usize), global_5);
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_3);
    write_u32(stack + 0x74, global_4);
    write_u32(stack + 0x78, global_7);
    write_u32(stack + 0x7C, global_8);
    write_u32(stack + 0x80, global_9);
    write_u32(stack + 0x84, global_10);
    write_u32(stack + 0x88, global_11);
    write_u32(stack + 0x8C, global_12);
    let method_call = platform::guest_fn!(platform::rel(0x8071_2870usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(platform::rel(0x8080_7028u32), global_11, global_10, global_9, global_8, global_7, global_4, global_3, global_6, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_F8DCu32), platform::rel(0x8080_70A0u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_F8E8usize), local_8c);
    write_u32(platform::rel(0x8082_F8ECusize), local_90);
    write_u32(platform::rel(0x8082_F8F0usize), local_94);
    write_u32(platform::rel(0x8082_F8F4usize), local_80);
    write_u32(platform::rel(0x8082_F8F8usize), local_84);
    write_u32(platform::rel(0x8082_F8FCusize), local_88);
    write_u32(platform::rel(0x8082_F900usize), local_74);
    write_u32(platform::rel(0x8082_F904usize), local_78);
    write_u32(platform::rel(0x8082_F908usize), local_7c);
    write_u32(platform::rel(0x8082_F8DCusize), platform::rel(0x8080_7110u32));
    write_u32(platform::rel(0x8082_F90Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F8DCu32), platform::rel(0x8071_4150u32), platform::rel(0x8082_F8D0u32), local_78, local_74, local_88, local_84, local_80);
    let global_13 = read_u32(platform::rel(0x8080_7034usize));
    let global_14 = read_u32(platform::rel(0x8080_7038usize));
    let global_15 = read_u32(platform::rel(0x8080_703Cusize));
    let global_16 = read_u32(platform::rel(0x8080_7040usize));
    let global_17 = read_u32(platform::rel(0x8080_7044usize));
    let global_18 = read_u32(platform::rel(0x8080_7048usize));
    let global_19 = read_u32(platform::rel(0x8080_704Cusize));
    let global_20 = read_u32(platform::rel(0x8080_7050usize));
    let global_21 = read_u32(platform::rel(0x8080_7054usize));
    write_u32(stack + 0x48, global_13);
    write_u32(stack + 0x4C, global_14);
    write_u32(stack + 0x50, global_15);
    write_u32(stack + 0x54, global_16);
    write_u32(stack + 0x58, global_17);
    write_u32(stack + 0x5C, global_18);
    write_u32(stack + 0x60, global_19);
    write_u32(stack + 0x64, global_20);
    write_u32(stack + 0x68, global_21);
    let method_call = platform::guest_fn!(platform::rel(0x8071_2880usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8080_704Cu32), global_20, global_19, global_18, global_17, global_16, global_15, global_14);
    call2(0x8015_F7C0, platform::rel(0x8082_F91Cu32), platform::rel(0x8080_70BCu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_F928usize), local_68);
    write_u32(platform::rel(0x8082_F92Cusize), local_6c);
    write_u32(platform::rel(0x8082_F930usize), local_70);
    write_u32(platform::rel(0x8082_F934usize), local_5c);
    write_u32(platform::rel(0x8082_F938usize), local_60);
    write_u32(platform::rel(0x8082_F93Cusize), local_64);
    write_u32(platform::rel(0x8082_F940usize), local_50);
    write_u32(platform::rel(0x8082_F944usize), local_54);
    write_u32(platform::rel(0x8082_F948usize), local_58);
    write_u32(platform::rel(0x8082_F91Cusize), platform::rel(0x8080_7110u32));
    write_u32(platform::rel(0x8082_F94Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F91Cu32), platform::rel(0x8071_4150u32), platform::rel(0x8082_F910u32), local_54, local_50, local_64, local_60, local_5c);
    let global_22 = read_u32(platform::rel(0x8080_7058usize));
    let global_23 = read_u32(platform::rel(0x8080_705Cusize));
    let global_24 = read_u32(platform::rel(0x8080_7060usize));
    let global_25 = read_u32(platform::rel(0x8080_7064usize));
    let global_26 = read_u32(platform::rel(0x8080_7068usize));
    let global_27 = read_u32(platform::rel(0x8080_706Cusize));
    let global_28 = read_u32(platform::rel(0x8080_7070usize));
    let global_29 = read_u32(platform::rel(0x8080_7074usize));
    let global_30 = read_u32(platform::rel(0x8080_7078usize));
    write_u32(stack + 0x24, global_22);
    write_u32(stack + 0x28, global_23);
    write_u32(stack + 0x2C, global_24);
    write_u32(stack + 0x30, global_25);
    write_u32(stack + 0x34, global_26);
    write_u32(stack + 0x38, global_27);
    write_u32(stack + 0x3C, global_28);
    write_u32(stack + 0x40, global_29);
    write_u32(stack + 0x44, global_30);
    let method_call = platform::guest_fn!(platform::rel(0x8071_2890usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x8080_7070u32), global_29, global_28, global_27, global_26, global_25, global_24, global_23);
    call2(0x8015_F7C0, platform::rel(0x8082_F95Cu32), platform::rel(0x8080_70D8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_F968usize), local_44);
    write_u32(platform::rel(0x8082_F96Cusize), local_48);
    write_u32(platform::rel(0x8082_F970usize), local_4c);
    write_u32(platform::rel(0x8082_F974usize), local_38);
    write_u32(platform::rel(0x8082_F978usize), local_3c);
    write_u32(platform::rel(0x8082_F97Cusize), local_40);
    write_u32(platform::rel(0x8082_F980usize), local_2c);
    write_u32(platform::rel(0x8082_F984usize), local_30);
    write_u32(platform::rel(0x8082_F988usize), local_34);
    write_u32(platform::rel(0x8082_F95Cusize), platform::rel(0x8080_7110u32));
    write_u32(platform::rel(0x8082_F98Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F95Cu32), platform::rel(0x8071_4150u32), platform::rel(0x8082_F950u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_31 = read_u32(platform::rel(0x8080_707Cusize));
    let global_32 = read_u32(platform::rel(0x8080_7080usize));
    let global_33 = read_u32(platform::rel(0x8080_7084usize));
    let global_34 = read_u32(platform::rel(0x8080_7088usize));
    let global_35 = read_u32(platform::rel(0x8080_708Cusize));
    let global_36 = read_u32(platform::rel(0x8080_7090usize));
    let global_37 = read_u32(platform::rel(0x8080_7094usize));
    let global_38 = read_u32(platform::rel(0x8080_7098usize));
    let global_39 = read_u32(platform::rel(0x8080_709Cusize));
    write_u32(stack, global_31);
    write_u32(stack + 4, global_32);
    write_u32(stack + 8, global_33);
    write_u32(stack + 0xC, global_34);
    write_u32(stack + 0x10, global_35);
    write_u32(stack + 0x14, global_36);
    write_u32(stack + 0x18, global_37);
    write_u32(stack + 0x1C, global_38);
    write_u32(stack + 0x20, global_39);
    let method_call = platform::guest_fn!(platform::rel(0x8071_28A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8080_7094u32), global_38, global_37, global_36, global_35, global_34, global_33, global_32);
    call2(0x8015_F7C0, platform::rel(0x8082_F99Cu32), platform::rel(0x8080_70F4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_F9A8usize), local_20);
    write_u32(platform::rel(0x8082_F9ACusize), local_24);
    write_u32(platform::rel(0x8082_F9B0usize), local_28);
    write_u32(platform::rel(0x8082_F9B4usize), local_14);
    write_u32(platform::rel(0x8082_F9B8usize), local_18);
    write_u32(platform::rel(0x8082_F9BCusize), local_1c);
    write_u32(platform::rel(0x8082_F9C0usize), local_8);
    write_u32(platform::rel(0x8082_F9C4usize), local_c);
    write_u32(platform::rel(0x8082_F9C8usize), local_10);
    write_u32(platform::rel(0x8082_F99Cusize), platform::rel(0x8080_7110u32));
    write_u32(platform::rel(0x8082_F9CCusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8082_F99Cu32), platform::rel(0x8071_4150u32), platform::rel(0x8082_F990u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807140F0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_807140f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x807141B0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80714290_807141b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8071_4290usize), field_30);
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
/// - Address: `0x80714400` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80714400(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80714AD0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80714b20_80714ad0(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(platform::rel(0x8071_4B20usize), arg3);
    }
    let result_2 = call2(0x8009_5480, arg3, arg4);
    result_2
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80714C60` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80714c60(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x584));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80714FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80714fa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80714FB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80714fb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80714FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80714fc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80715060` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80715060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807150D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807150d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807150E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807150e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80715150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80715150() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80715160` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80715160() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80715350` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80715350() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_749Cusize));
    let global_2 = read_u32(platform::rel(0x8080_74A0usize));
    let global_3 = read_u32(platform::rel(0x8080_74A4usize));
    let global_4 = read_u32(platform::rel(0x8080_74A8usize));
    let global_5 = read_u32(platform::rel(0x8080_74ACusize));
    let global_6 = read_u32(platform::rel(0x8080_74B0usize));
    let global_7 = read_u32(platform::rel(0x8080_74B4usize));
    let global_8 = read_u32(platform::rel(0x8080_74B8usize));
    let global_9 = read_u32(platform::rel(0x8080_74BCusize));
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
    method_call(platform::rel(0x8082_F9E0u32), platform::rel(0x8080_752Cu32), platform::rel(0x8080_74B4u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_F9E0usize), platform::rel(0x8080_75ACu32));
    write_u32(platform::rel(0x8082_F9ECusize), local_8c);
    write_u32(platform::rel(0x8082_F9F0usize), local_90);
    write_u32(platform::rel(0x8082_F9F4usize), local_94);
    write_u32(platform::rel(0x8082_F9F8usize), local_80);
    write_u32(platform::rel(0x8082_F9FCusize), local_84);
    write_u32(platform::rel(0x8082_FA00usize), local_88);
    write_u32(platform::rel(0x8082_FA04usize), local_74);
    write_u32(platform::rel(0x8082_FA08usize), local_78);
    write_u32(platform::rel(0x8082_FA0Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_F9E0u32), platform::rel(0x8071_5690u32), platform::rel(0x8082_F9D0u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_74C0usize));
    let global_11 = read_u32(platform::rel(0x8080_74C4usize));
    let global_12 = read_u32(platform::rel(0x8080_74C8usize));
    let global_13 = read_u32(platform::rel(0x8080_74CCusize));
    let global_14 = read_u32(platform::rel(0x8080_74D0usize));
    let global_15 = read_u32(platform::rel(0x8080_74D4usize));
    let global_16 = read_u32(platform::rel(0x8080_74D8usize));
    let global_17 = read_u32(platform::rel(0x8080_74DCusize));
    let global_18 = read_u32(platform::rel(0x8080_74E0usize));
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
    method_call(platform::rel(0x8082_FA20u32), platform::rel(0x8080_7548u32), platform::rel(0x8080_74D8u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_FA20usize), platform::rel(0x8080_75ACu32));
    write_u32(platform::rel(0x8082_FA2Cusize), local_68);
    write_u32(platform::rel(0x8082_FA30usize), local_6c);
    write_u32(platform::rel(0x8082_FA34usize), local_70);
    write_u32(platform::rel(0x8082_FA38usize), local_5c);
    write_u32(platform::rel(0x8082_FA3Cusize), local_60);
    write_u32(platform::rel(0x8082_FA40usize), local_64);
    write_u32(platform::rel(0x8082_FA44usize), local_50);
    write_u32(platform::rel(0x8082_FA48usize), local_54);
    write_u32(platform::rel(0x8082_FA4Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FA20u32), platform::rel(0x8071_5690u32), platform::rel(0x8082_FA10u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_74E4usize));
    let global_20 = read_u32(platform::rel(0x8080_74E8usize));
    let global_21 = read_u32(platform::rel(0x8080_74ECusize));
    let global_22 = read_u32(platform::rel(0x8080_74F0usize));
    let global_23 = read_u32(platform::rel(0x8080_74F4usize));
    let global_24 = read_u32(platform::rel(0x8080_74F8usize));
    let global_25 = read_u32(platform::rel(0x8080_74FCusize));
    let global_26 = read_u32(platform::rel(0x8080_7500usize));
    let global_27 = read_u32(platform::rel(0x8080_7504usize));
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
    method_call(platform::rel(0x8082_FA60u32), platform::rel(0x8080_756Cu32), platform::rel(0x8080_74FCu32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_FA60usize), platform::rel(0x8080_75ACu32));
    write_u32(platform::rel(0x8082_FA6Cusize), local_44);
    write_u32(platform::rel(0x8082_FA70usize), local_48);
    write_u32(platform::rel(0x8082_FA74usize), local_4c);
    write_u32(platform::rel(0x8082_FA78usize), local_38);
    write_u32(platform::rel(0x8082_FA7Cusize), local_3c);
    write_u32(platform::rel(0x8082_FA80usize), local_40);
    write_u32(platform::rel(0x8082_FA84usize), local_2c);
    write_u32(platform::rel(0x8082_FA88usize), local_30);
    write_u32(platform::rel(0x8082_FA8Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FA60u32), platform::rel(0x8071_5690u32), platform::rel(0x8082_FA50u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_7508usize));
    let global_29 = read_u32(platform::rel(0x8080_750Cusize));
    let global_30 = read_u32(platform::rel(0x8080_7510usize));
    let global_31 = read_u32(platform::rel(0x8080_7514usize));
    let global_32 = read_u32(platform::rel(0x8080_7518usize));
    let global_33 = read_u32(platform::rel(0x8080_751Cusize));
    let global_34 = read_u32(platform::rel(0x8080_7520usize));
    let global_35 = read_u32(platform::rel(0x8080_7524usize));
    let global_36 = read_u32(platform::rel(0x8080_7528usize));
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
    method_call(platform::rel(0x8082_FAA0u32), platform::rel(0x8080_758Cu32), platform::rel(0x8080_7520u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_FAA0usize), platform::rel(0x8080_75ACu32));
    write_u32(platform::rel(0x8082_FAACusize), local_20);
    write_u32(platform::rel(0x8082_FAB0usize), local_24);
    write_u32(platform::rel(0x8082_FAB4usize), local_28);
    write_u32(platform::rel(0x8082_FAB8usize), local_14);
    write_u32(platform::rel(0x8082_FABCusize), local_18);
    write_u32(platform::rel(0x8082_FAC0usize), local_1c);
    write_u32(platform::rel(0x8082_FAC4usize), global_28);
    write_u32(platform::rel(0x8082_FAC8usize), local_c);
    write_u32(platform::rel(0x8082_FACCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_FAA0u32), platform::rel(0x8071_5690u32), platform::rel(0x8082_FA90u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807156F0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807156f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80715780` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80715780(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80715B30` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_80715930_80715b30(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x670, field_b0);
    call1(platform::rel(0x8071_5930usize), this as u32);
    let global = read_f32(platform::rel(0x807C_CD34usize));
    write_f32(this + 0xDC, global);
    let field_e4 = read_f32(this + 0xE4);
    write_f32(this + 0xE0, global);
    let global_2 = read_f32(platform::rel(0x807C_CD38usize));
    let global_3 = read_f32(platform::rel(0x807C_CD30usize));
    let global_4 = read_f32(platform::rel(0x807C_CD3Cusize));
    let global_5 = read_f32(platform::rel(0x807C_CD40usize));
    write_f32(stack + 8, global);
    write_f32(stack + 0xC, global);
    write_f32(stack + 0x10, field_e4);
    write_f32(stack + 0x14, global_2);
    write_f32(stack + 0x18, global_3);
    write_f32(stack + 0x1C, global_4);
    write_f32(stack + 0x20, global_5);
    write_u32(stack + 0x24, platform::rel(0x8071_5A60u32));
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_f32(stack, global);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(stack + 4, global);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x550) as u32, this as u32, (stack + 0x14) as u32, 3, field_38f, (stack + 8) as u32, global_4, global_3, global_2, global, field_e4);
    call1(0x8007_F900, (this + 0x550) as u32);
    let field_670 = read_f32(this + 0x670);
    let global_6 = read_f32(platform::rel(0x807C_CCE8usize));
    let global_7 = read_f32(platform::rel(0x807C_CD08usize));
    let global_8 = read_f32(platform::rel(0x807C_CD30usize));
    let global_9 = read_f32(platform::rel(0x807C_CD44usize));
    let global_10 = read_f32(platform::rel(0x807C_CD48usize));
    let global_11 = read_f32(platform::rel(0x807C_CD4Cusize));
    let global_12 = read_f32(platform::rel(0x807C_CCDCusize));
    let global_13 = read_f32(platform::rel(0x807C_CCE0usize));
    let global_14 = read_f32(platform::rel(0x807C_CCFCusize));
    let global_15 = read_f32(platform::rel(0x807C_CD00usize));
    write_f32(this + 0x320, global_8);
    write_f32(this + 0x324, global_9);
    write_f32(this + 0x318, global_10);
    write_f32(this + 0x31C, global_11);
    write_u8(this + 0x664, 0);
    write_f32(this + 0x674, global_12);
    write_f32(this + 0x678, global_13);
    write_u32(this + 0x67C, 3);
    write_f32(this + 0x680, fadds(f64::from(field_670), f64::from(global_6)));
    write_f32(this + 0x684, global_14);
    write_f32(this + 0x688, global_15);
    write_u32(this + 0x68C, 3);
    write_f32(this + 0x690, fadds(f64::from(field_670), f64::from(global_7)));
    write_u32(this + 0x698, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_FBA0u32), platform::rel(0x807C_CCA8u32), global_15, global_14, fadds(f64::from(field_670), f64::from(global_6)), global_13, global_12, global_11, global_10, global_9);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80715D50` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80715da0_80715d50(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(platform::rel(0x8071_5DA0usize), arg3);
    }
    let result_2 = call2(0x8009_5480, arg3, arg4);
    result_2
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80715EA0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80715ea0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x550));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807161B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807161b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807161C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807161c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807161D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807161d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807161E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807161e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807161F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807161f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716200` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716210() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716230() {
}

/// Calls `0x80167940`.
///
/// # Original (untabled)
/// - Address: `0x807162D0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_80167940_807162d0(arg3: u32) -> u32 {
    let result = call2(0x8016_7940, arg3.wrapping_add(0x638), 0);
    result
}

/// Stores 2 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80716330` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_ec_80716330(this: usize) -> f32 {
    let field_670 = read_f32(this + 0x670);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_CD10usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x114, fsubs(f64::from(field_670), f64::from(field_b0)));
    field_670
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716360() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807164A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807164a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716630() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80716640` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80716640(this: usize) -> u32 {
    let field_7c4 = u32::from(read_u16(this + 0x7C4));
    if field_7c4 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_FCA0u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716670` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80716670(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_CD30usize));
    let global_2 = read_f32(platform::rel(0x807C_CCACusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xEC, -global_2);
    -global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807166A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807166a0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716710` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80716710(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_CD30usize));
    let global_2 = read_f32(platform::rel(0x807C_CCBCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xEC, -global_2);
    -global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716740` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716740() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x807167C0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_e8_807167c0(this: usize) {
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x7C4, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807167E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807167e0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x807167F0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_d4_807167f0(this: usize) -> u32 {
    let field_7c4 = u32::from(read_u16(this + 0x7C4));
    if field_7c4 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_FD60u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716820` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_e8_80716820(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_CD30usize));
    let global_2 = read_f32(platform::rel(0x807C_CCC0usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716850() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x807168C0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_e8_807168c0(this: usize) -> f32 {
    let field_674 = read_f32(this + 0x674);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, -field_674);
    write_f32(this + 0xF0, global);
    -field_674
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807168E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807168e0() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716950` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80716950(this: usize) {
    let field_67c = read_u32(this + 0x67C);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x7C4, field_67c as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716970() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80716980` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80716980(this: usize) -> u32 {
    let field_7c4 = u32::from(read_u16(this + 0x7C4));
    if field_7c4 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_FE20u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x807169B0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_e8_807169b0(this: usize) -> f32 {
    let field_678 = read_f32(this + 0x678);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, field_678);
    write_f32(this + 0xF0, global);
    field_678
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807169D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807169d0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716A40` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80716a40(this: usize) -> f32 {
    let field_684 = read_f32(this + 0x684);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, field_684);
    write_f32(this + 0xF0, global);
    field_684
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716A60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716a60() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716AD0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80716ad0(this: usize) {
    let field_68c = read_u32(this + 0x68C);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x7C4, field_68c as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716AF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716af0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80716B00` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80716b00(this: usize) -> u32 {
    let field_7c4 = u32::from(read_u16(this + 0x7C4));
    if field_7c4 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_FEE0u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80716B30` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80716b30(this: usize) -> f32 {
    let field_688 = read_f32(this + 0x688);
    let global = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, -field_688);
    write_f32(this + 0xF0, global);
    -field_688
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80716B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80716b50() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80716BC0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8016d4b0_80716bc0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x69C) as u32) != 0 {
            if ((this + 0x69C) as u32) != 0 {
                write_u32(this + 0x69C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x69C) as u32, 0x8032_9958);
                if ((this + 0x69C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x69C) as u32, 0);
                }
            }
        }
        call2(0x8016_76A0, (this + 0x638) as u32, 0xFFFF_FFFF);
        call2(0x8007_F810, (this + 0x550) as u32, 0xFFFF_FFFF);
        call2(0x8016_A340, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807179C0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807179c0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80717A50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80717a50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80717D90` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_800454c0_80717d90(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_CD98usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_CD98usize) + 4)));
    let global_2 = read_f32(platform::rel(0x807C_CD7Cusize));
    let global_3 = read_f32(platform::rel(0x807C_CD78usize));
    let field_4 = read_u32(this + 4);
    let global_4 = read_f32(platform::rel(0x807C_CD80usize));
    write_u32(stack + 0x34, ((field_4 >> 12) & 0xF).wrapping_add(2));
    let global_5 = read_f32(platform::rel(0x807C_CD84usize));
    write_u32(stack + 0x30, 0x4330_0000);
    let local_38 = f64::from_bits((u64::from(read_u32(stack + 0x30)) << 32) | u64::from(read_u32(stack + 0x30 + 4)));
    write_u32(stack + 0x2C, (field_4 & 0xF).wrapping_add(2));
    write_u32(stack + 0x28, 0x4330_0000);
    let local_30 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
    write_f32(this + 0xDC, global_3);
    let global_6 = read_f32(platform::rel(0x807C_CD88usize));
    let global_7 = read_f32(platform::rel(0x807C_CD8Cusize));
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let global_8 = read_f32(platform::rel(0x807C_CD90usize));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_7);
    write_f32(stack + 0xC, global_8);
    write_f32(stack + 0x10, global_8);
    write_f32(stack + 0x14, (f64::from(global_2) * f64::from(fsubs(local_30, global))) as f32);
    write_f32(stack + 0x18, -((f64::from(global_2) * f64::from(fsubs(local_38, global))) as f32));
    let method_call = platform::guest_fn!(0x8004_54C0, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((stack + 0xC) as u32, 0x4330_0000, global_8, global_7, global_6, global_5, global_4, (f64::from(global_2) * f64::from(fsubs(local_30, global))) as f32, global_3);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack, field_dc);
    let field_e0 = read_f32(this + 0xE0);
    write_f32(stack + 4, field_e0);
    let field_e4 = read_f32(this + 0xE4);
    write_f32(stack + 8, field_e4);
    let field_38f = u32::from(read_u8(this + 0x38F));
    call6(0x8007_FB10, (this + 0x3DC) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32);
    call1(0x8004_54F0, this as u32);
    call1(0x8007_F900, (this + 0x3DC) as u32);
    let global_9 = read_f32(platform::rel(0x807C_CD90usize));
    let method_call = platform::guest_fn!(0x800B_FC60, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x4C0) as u32, (field_4 & 0xF).wrapping_add(2), ((field_4 >> 12) & 0xF).wrapping_add(2), 0, 3, global_9);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x49FC, field_ac);
    write_f32(this + 0x4A00, field_b0);
    write_f32(this + 0x4A04, field_b4);
    let method_call = platform::guest_fn!(0x8004_2B40, fn(u32, f32, f32) -> u32);
    let result_6 = method_call(this as u32, field_b0, field_ac);
    result_6
}

/// Calls `0x800BFD80`.
///
/// # Original (untabled)
/// - Address: `0x80717F70` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800bfd80_80717f70(arg3: u32) -> u32 {
    call1(0x800B_FD80, arg3.wrapping_add(0x4C0));
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80717FA0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_80717fa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4C0) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4DC), platform::rel(0x8071_7CF0u32), 0x2290, 2);
            call2(0x8006_9060, arg3.wrapping_add(0x4C0), 0xFFFF_FFFF);
        }
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3DC), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718050` (`d_basesNP`), 208 bytes.
pub unsafe fn create_80718050() -> u32 {
    let result = call1(0x8016_28C0, 0x5D0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_7EF4u32));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80718190` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_80718190(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8007_F810, arg3.wrapping_add(0x4E4), 0xFFFF_FFFF);
                call4(0x802D_CA98, arg3.wrapping_add(0x48C), 0x8016_76A0, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_6A70, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
                call2(0x8006_42B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718260` (`d_basesNP`), 208 bytes.
pub unsafe fn create_80718260() -> u32 {
    let result = call1(0x8016_28C0, 0x5D0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_7FD4u32));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807183A0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_807183a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8007_F810, arg3.wrapping_add(0x4E4), 0xFFFF_FFFF);
                call4(0x802D_CA98, arg3.wrapping_add(0x48C), 0x8016_76A0, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_6A70, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
                call2(0x8006_42B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718470` (`d_basesNP`), 208 bytes.
pub unsafe fn create_80718470() -> u32 {
    let result = call1(0x8016_28C0, 0x5D0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_80B4u32));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807185B0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_807185b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8007_F810, arg3.wrapping_add(0x4E4), 0xFFFF_FFFF);
                call4(0x802D_CA98, arg3.wrapping_add(0x48C), 0x8016_76A0, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_6A70, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
                call2(0x8006_42B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718680` (`d_basesNP`), 208 bytes.
pub unsafe fn create_80718680() -> u32 {
    let result = call1(0x8016_28C0, 0x5D0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_8194u32));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807187C0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_807187c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8007_F810, arg3.wrapping_add(0x4E4), 0xFFFF_FFFF);
                call4(0x802D_CA98, arg3.wrapping_add(0x48C), 0x8016_76A0, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_6A70, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
                call2(0x8006_42B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718890` (`d_basesNP`), 208 bytes.
pub unsafe fn create_80718890() -> u32 {
    let result = call1(0x8016_28C0, 0x5D0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_8274u32));
    }
    result
}

/// Calls `0x80045590`.
///
/// # Original (untabled)
/// - Address: `0x80718A60` (`d_basesNP`), 124 bytes.
pub unsafe fn call_80045590_80718a60(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_CDE4usize));
    let global_2 = read_f32(platform::rel(0x807C_CDE8usize));
    let global_3 = read_f32(platform::rel(0x807C_CDECusize));
    let global_4 = read_f32(platform::rel(0x807C_CDF0usize));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_4);
    let method_call = platform::guest_fn!(0x8004_5590, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, 2, 0xA, platform::rel(0x8071_8960u32), platform::rel(0x807C_CDE0u32), global_3, global_2, global);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x5CD, 0xFF);
    write_u8(this + 0x5CC, ((field_4 >> 8) & 0xFF) as u8);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80718AE0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80064f50_80718ae0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    let chosen: u32;
    if result != 0 {
        chosen = 1;
    } else {
        call1(platform::rel(0x8071_89D0usize), this as u32);
        write_u8(this + 0x5CD, 0xFF);
        let result_3 = call1(0x8004_5B10, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80718B40` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_80718b40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8007_F810, arg3.wrapping_add(0x4E4), 0xFFFF_FFFF);
                call4(0x802D_CA98, arg3.wrapping_add(0x48C), 0x8016_76A0, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x434), 0x8016_6A70, 0x2C, 2);
                call4(0x802D_CA98, arg3.wrapping_add(0x3B4), 0x8016_9D20, 0x40, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
                call2(0x8006_42B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80718C10` (`d_basesNP`), 224 bytes.
pub unsafe fn create_80718c10() -> u32 {
    let result = call1(0x8016_28C0, 0xA10);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_8440u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x8080_8440u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x588) as usize, 0);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x590));
        write_u32(result.wrapping_add(0x584) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5AC) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x5B0));
        call5(0x802D_C9A0, result.wrapping_add(0x6A0), platform::rel(0x8064_1E10u32), platform::rel(0x8064_1E50u32), 0x114, 1);
        call5(0x802D_C9A0, result.wrapping_add(0x7B4), platform::rel(0x8060_F590u32), platform::rel(0x8060_C0F0u32), 0x128, 2);
    }
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80718FD0` (`d_basesNP`), 628 bytes.
pub unsafe fn step_through_8007fda0_80718fd0(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_6 = read_u32(object_394 + 0x10) as usize;
    call1(method_6, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x5B0) as u32);
    call1(platform::rel(0x8071_9250usize), this as u32);
    let field_a08 = read_f32(this + 0xA08);
    let global = read_f32(platform::rel(0x807C_CE00usize));
    if field_a08 > global {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x394) as u32, field_a08);
        let vtable = read_u32(result_4 as usize) as usize;
        let method_5 = read_u32(vtable + 0x14) as usize;
        let result_5 = call2(method_5, result_4, platform::rel(0x8082_FF28u32));
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            call2(0x8006_CED0, (stack + 0x20) as u32, this as u32);
            let pointer = read_u32(0x8042_9E00) as usize;
            let global_2 = read_f32(platform::rel(0x807C_CE04usize));
            let field_b4 = read_f32(this + 0xB4);
            let field_3c = read_f32(pointer + 0x3C);
            let global_3 = read_f32(platform::rel(0x8080_8434usize));
            let local_28 = read_f32(stack + 0x20);
            write_f32(stack + 0x50, local_28);
            write_f32(stack + 0x54, fadds(f64::from(field_3c), f64::from(global_3)));
            let global_4 = read_f32(platform::rel(0x807C_CE14usize));
            write_f32(stack + 0x58, (f64::from(global_2) * f64::from(field_b4)) as f32);
            let field_318 = read_f32(this + 0x318);
            write_f32(stack + 0x48, global_4);
            write_f32(stack + 0x44, (f64::from(global_2) * f64::from(field_318)) as f32);
            write_f32(stack + 0x4C, global_4);
            write_u16(stack, 0);
            write_u16(stack + 2, 0);
            write_u16(stack + 4, 0x8000);
            let object_8dc = read_u32(this + 0x8DC) as usize;
            let method_9 = read_u32(object_8dc + 0xA0) as usize;
            let method_call = platform::guest_fn!(method_9, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x8DC) as u32, platform::rel(0x8080_8394u32), 0, (stack + 0x50) as u32, stack as u32, 0, 0, (f64::from(global_2) * f64::from(field_318)) as f32, global_2, fadds(f64::from(field_3c), f64::from(global_3)), (f64::from(global_2) * f64::from(field_b4)) as f32);
            let object_8dc_2 = read_u32(this + 0x8DC) as usize;
            let method_8 = read_u32(object_8dc_2 + 0x74) as usize;
            call4(method_8, (this + 0x8DC) as u32, (stack + 0x44) as u32, 0, 3);
            let object_8dc_3 = read_u32(this + 0x8DC) as usize;
            let field_a08_2 = read_f32(this + 0xA08);
            let global_5 = read_f32(platform::rel(0x8080_8430usize));
            let method_2 = read_u32(object_8dc_3 + 0x2C) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
            method_call((this + 0x8DC) as u32, 3, (f64::from(field_a08_2) * f64::from(global_5)) as f32);
        } else {
            call2(0x8006_CED0, (stack + 0x14) as u32, this as u32);
            call2(0x8006_CED0, (stack + 8) as u32, this as u32);
            let global_6 = read_f32(platform::rel(0x807C_CE04usize));
            let field_b4_2 = read_f32(this + 0xB4);
            let local_14 = read_f32(stack + 0xC);
            let local_1c = read_f32(stack + 0x14);
            write_f32(stack + 0x38, local_1c);
            let global_7 = read_f32(platform::rel(0x807C_CE14usize));
            write_f32(stack + 0x3C, local_14);
            write_f32(stack + 0x40, (f64::from(global_6) * f64::from(field_b4_2)) as f32);
            let field_31c = read_f32(this + 0x31C);
            let field_318_2 = read_f32(this + 0x318);
            write_f32(stack + 0x34, global_7);
            write_f32(stack + 0x2C, (f64::from(global_6) * f64::from(field_318_2)) as f32);
            write_f32(stack + 0x30, (f64::from(global_6) * f64::from(field_31c)) as f32);
            let object_7b4 = read_u32(this + 0x7B4) as usize;
            let method_4 = read_u32(object_7b4 + 0xA0) as usize;
            let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call((this + 0x7B4) as u32, platform::rel(0x8080_83A8u32), 0, (stack + 0x38) as u32, 0, 0, (f64::from(global_6) * f64::from(field_318_2)) as f32, (f64::from(global_6) * f64::from(field_31c)) as f32, field_318_2);
            let object_7b4_2 = read_u32(this + 0x7B4) as usize;
            let method_7 = read_u32(object_7b4_2 + 0x74) as usize;
            call4(method_7, (this + 0x7B4) as u32, (stack + 0x2C) as u32, 0, 3);
            let object_7b4_3 = read_u32(this + 0x7B4) as usize;
            let field_a08_3 = read_f32(this + 0xA08);
            let global_8 = read_f32(platform::rel(0x8080_8430usize));
            let method = read_u32(object_7b4_3 + 0x2C) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x7B4) as u32, 3, platform::rel(0x8080_83D4u32), (f64::from(field_a08_3) * f64::from(global_8)) as f32);
        }
    }
    let field_698 = read_u32(this + 0x698);
    write_u32(this + 0x698, field_698.wrapping_add(1));
    1
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x807193A0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_807193a0(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807193B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_807193b0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Stores to `+0xA08`.
///
/// # Original (untabled)
/// - Address: `0x80719410` (`d_basesNP`), 8 bytes.
pub unsafe fn set_a08_80719410(this: usize, value1: f32) {
    write_f32(this + 0xA08, value1);
}

/// Reads the field at `+0xA08`.
///
/// # Original (untabled)
/// - Address: `0x80719420` (`d_basesNP`), 8 bytes.
pub unsafe fn get_a08_80719420(this: usize) -> f32 {
    let field_a08 = read_f32(this + 0xA08);
    field_a08
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80719430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80719430() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80719440` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80719440(this: usize) -> u32 {
    let object_584 = read_u32(this + 0x584) as usize;
    let method = read_u32(object_584 + 0x14) as usize;
    let result = call1(method, (this + 0x584) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80719450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80719450() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807197A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807197a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807197B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807197b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807197C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807197c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807197D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807197d0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807197E0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_802dca98_807197e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x7B4), platform::rel(0x8060_C0F0u32), 0x128, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x6A0), platform::rel(0x8064_1E50u32), 0x114, 1);
        call2(0x8007_F810, arg3.wrapping_add(0x5B0), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807198A0` (`d_basesNP`), 728 bytes.
pub unsafe fn step_through_8015f7c0_807198a0() -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_u32(platform::rel(0x8080_8778usize));
    let global_3 = read_f32(0x8037_7DD0);
    let global_4 = read_f32(0x8037_7DCC);
    let global_5 = read_u32(platform::rel(0x8080_877Cusize));
    let global_6 = read_u32(platform::rel(0x8080_8780usize));
    let global_7 = read_u32(platform::rel(0x8080_8784usize));
    let global_8 = read_u32(platform::rel(0x8080_8788usize));
    let global_9 = read_u32(platform::rel(0x8080_878Cusize));
    let global_10 = read_u32(platform::rel(0x8080_8790usize));
    let global_11 = read_u32(platform::rel(0x8080_8794usize));
    let global_12 = read_u32(platform::rel(0x8080_8798usize));
    write_f32(platform::rel(0x8082_FF10usize), global);
    write_f32(platform::rel(0x8082_FF14usize), global_4);
    write_f32(platform::rel(0x8082_FF18usize), global_3);
    write_u32(stack + 0x54, global_2);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    write_u32(stack + 0x6C, global_10);
    write_u32(stack + 0x70, global_11);
    write_u32(stack + 0x74, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x8082_FF28u32), platform::rel(0x8080_87E4u32), platform::rel(0x8080_8790u32), global_11, global_10, global_9, global_8, global_7, global_4, global);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    write_u32(platform::rel(0x8082_FF28usize), platform::rel(0x8080_8838u32));
    write_u32(platform::rel(0x8082_FF34usize), local_74);
    write_u32(platform::rel(0x8082_FF38usize), local_78);
    write_u32(platform::rel(0x8082_FF3Cusize), local_7c);
    write_u32(platform::rel(0x8082_FF40usize), local_68);
    write_u32(platform::rel(0x8082_FF44usize), local_6c);
    write_u32(platform::rel(0x8082_FF48usize), local_70);
    write_u32(platform::rel(0x8082_FF4Cusize), local_5c);
    write_u32(platform::rel(0x8082_FF50usize), local_60);
    write_u32(platform::rel(0x8082_FF54usize), local_64);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FF28u32), platform::rel(0x8071_9B80u32), platform::rel(0x8082_FF1Cu32), local_60, local_5c, local_70, local_6c, local_68);
    let global_13 = read_u32(platform::rel(0x8080_879Cusize));
    let global_14 = read_u32(platform::rel(0x8080_87A0usize));
    let global_15 = read_u32(platform::rel(0x8080_87A4usize));
    let global_16 = read_u32(platform::rel(0x8080_87A8usize));
    let global_17 = read_u32(platform::rel(0x8080_87ACusize));
    let global_18 = read_u32(platform::rel(0x8080_87B0usize));
    let global_19 = read_u32(platform::rel(0x8080_87B4usize));
    let global_20 = read_u32(platform::rel(0x8080_87B8usize));
    let global_21 = read_u32(platform::rel(0x8080_87BCusize));
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FF68u32), platform::rel(0x8080_8800u32), platform::rel(0x8080_87B4u32), global_20, global_19, global_18, global_17, global_16);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    write_u32(platform::rel(0x8082_FF68usize), platform::rel(0x8080_8838u32));
    write_u32(platform::rel(0x8082_FF74usize), local_50);
    write_u32(platform::rel(0x8082_FF78usize), local_54);
    write_u32(platform::rel(0x8082_FF7Cusize), local_58);
    write_u32(platform::rel(0x8082_FF80usize), local_44);
    write_u32(platform::rel(0x8082_FF84usize), local_48);
    write_u32(platform::rel(0x8082_FF88usize), local_4c);
    write_u32(platform::rel(0x8082_FF8Cusize), local_38);
    write_u32(platform::rel(0x8082_FF90usize), local_3c);
    write_u32(platform::rel(0x8082_FF94usize), local_40);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FF68u32), platform::rel(0x8071_9B80u32), platform::rel(0x8082_FF58u32), local_3c, local_38, local_4c, local_48, local_44);
    let global_22 = read_u32(platform::rel(0x8080_87C0usize));
    let global_23 = read_u32(platform::rel(0x8080_87C4usize));
    let global_24 = read_u32(platform::rel(0x8080_87C8usize));
    let global_25 = read_u32(platform::rel(0x8080_87CCusize));
    let global_26 = read_u32(platform::rel(0x8080_87D0usize));
    let global_27 = read_u32(platform::rel(0x8080_87D4usize));
    let global_28 = read_u32(platform::rel(0x8080_87D8usize));
    let global_29 = read_u32(platform::rel(0x8080_87DCusize));
    let global_30 = read_u32(platform::rel(0x8080_87E0usize));
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_FFA8u32), platform::rel(0x8080_881Cu32), platform::rel(0x8080_87D8u32), global_29, global_28, global_27, global_26, global_25);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    write_u32(platform::rel(0x8082_FFA8usize), platform::rel(0x8080_8838u32));
    write_u32(platform::rel(0x8082_FFB4usize), local_2c);
    write_u32(platform::rel(0x8082_FFB8usize), local_30);
    write_u32(platform::rel(0x8082_FFBCusize), local_34);
    write_u32(platform::rel(0x8082_FFC0usize), local_20);
    write_u32(platform::rel(0x8082_FFC4usize), local_24);
    write_u32(platform::rel(0x8082_FFC8usize), local_28);
    write_u32(platform::rel(0x8082_FFCCusize), local_14);
    write_u32(platform::rel(0x8082_FFD0usize), local_18);
    write_u32(platform::rel(0x8082_FFD4usize), local_1c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_FFA8u32), platform::rel(0x8071_9B80u32), platform::rel(0x8082_FF98u32), local_18, local_14, local_28, local_24, local_20);
    let global_31 = u32::from(read_u8(platform::rel(0x8082_FFD8usize)));
    let chosen: u32;
    if (global_31 as i8 as u32) == 0 {
        let global_32 = read_f32(platform::rel(0x807C_CE14usize));
        write_f32(stack, global_32);
        write_f32(stack + 4, global_32);
        write_f32(stack + 8, global_32);
        write_f32(platform::rel(0x8080_841Cusize), global_32);
        write_f32(platform::rel(0x8080_8420usize), global_32);
        write_f32(platform::rel(0x8080_8424usize), global_32);
        write_u8(platform::rel(0x8082_FFD8usize), 1);
        chosen = platform::rel(0x8080_83D4u32);
    } else {
        chosen = result_6;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80719BE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80719be0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80719C70` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80719c70(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80719F50` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_801680e0_80719f50(this: usize) -> u32 {
    let field_5bc = read_u32(this + 0x5BC);
    if field_5bc == 0 {
        let global = read_f32(platform::rel(0x807C_CE38usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, global);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x1C) as usize;
        call1(method, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 1 {
        let global_2 = read_f32(platform::rel(0x807C_CE40usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x584) as u32, platform::rel(0x807C_CE38u32), global_2);
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544_2 + 0x1C) as usize;
        call1(method_3, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 2 {
        let global_3 = read_f32(platform::rel(0x807C_CE48usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x584) as u32, platform::rel(0x807C_CE38u32), global_3);
        let object_544_3 = read_u32(this + 0x544) as usize;
        let method_6 = read_u32(object_544_3 + 0x1C) as usize;
        call1(method_6, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 3 {
        let global_4 = read_f32(platform::rel(0x807C_CE50usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x584) as u32, platform::rel(0x807C_CE38u32), global_4);
        let object_544_4 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544_4 + 0x1C) as usize;
        call1(method_2, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 4 {
        let global_5 = read_f32(platform::rel(0x807C_CE58usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x584) as u32, platform::rel(0x807C_CE38u32), global_5);
        let object_544_5 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544_5 + 0x1C) as usize;
        call1(method_5, (this + 0x544) as u32);
        return 1;
    }
    let global_6 = read_f32(platform::rel(0x807C_CE60usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_6);
    let object_544_6 = read_u32(this + 0x544) as usize;
    let method_4 = read_u32(object_544_6 + 0x1C) as usize;
    call1(method_4, (this + 0x544) as u32);
    1
}

/// Runs 41 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071A020` (`d_basesNP`), 436 bytes.
pub unsafe fn step_through_80064af0_8071a020(this: usize) -> u32 {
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
    let field_38f = u32::from(read_u8(this + 0x38F));
    if field_38f == 0 {
        let global = read_f32(platform::rel(0x807C_CE78usize));
        write_f32(stack + 0x1C, global);
    } else {
        let global_2 = read_f32(platform::rel(0x807C_CE7Cusize));
        write_f32(stack + 0x1C, global_2);
    }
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
    let field_5bc = read_u32(this + 0x5BC);
    if field_5bc == 0 {
        let global_3 = read_f32(platform::rel(0x807C_CE3Cusize));
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_3, global_3, global_3);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544 + 0x14) as usize;
        call1(method_5, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 1 {
        let global_4 = read_f32(platform::rel(0x807C_CE44usize));
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_4, global_4, global_4);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_6 = read_u32(object_544_2 + 0x14) as usize;
        call1(method_6, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 2 {
        let global_5 = read_f32(platform::rel(0x807C_CE4Cusize));
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_5, global_5, global_5);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544_3 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544_3 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 3 {
        let global_6 = read_f32(platform::rel(0x807C_CE54usize));
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_6, global_6, global_6);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544_4 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544_4 + 0x14) as usize;
        call1(method_2, (this + 0x544) as u32);
        return 1;
    }
    if field_5bc == 4 {
        let global_7 = read_f32(platform::rel(0x807C_CE5Cusize));
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_7, global_7, global_7);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let object_544_5 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544_5 + 0x14) as usize;
        call1(method_4, (this + 0x544) as u32);
        return 1;
    }
    let global_8 = read_f32(platform::rel(0x807C_CE60usize));
    let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_8, global_8, global_8);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let object_544_6 = read_u32(this + 0x544) as usize;
    let method_3 = read_u32(object_544_6 + 0x14) as usize;
    call1(method_3, (this + 0x544) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071A1E0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_8071a1e0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8071A2C0` (`d_basesNP`), 188 bytes.
pub unsafe fn create_8071a2c0() -> u32 {
    let result = call1(0x8016_28C0, 0x17C8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_8BD8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x8080_8BD8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x544) as usize, platform::rel(0x8080_8E58u32));
        let global = read_f32(platform::rel(0x807C_CE80usize));
        write_f32(result.wrapping_add(0x5AC) as usize, global);
        write_f32(result.wrapping_add(0x5B0) as usize, global);
        write_u32(result.wrapping_add(0x5B4) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x5B8) as usize, 0xFF);
        call5(0x802D_C9A0, result.wrapping_add(0xCC4), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0xC8);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8071A380` (`d_basesNP`), 128 bytes.
pub unsafe fn destroy_8071a380(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x780), platform::rel(0x8060_1CD0u32), 0xC, 0xC8);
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

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8071AD60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8071ad60(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80007DE0`.
///
/// # Original (untabled)
/// - Address: `0x8071ADE0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80007de0_8071ade0(arg3: u32) -> u32 {
    let result = call1(0x8000_7DE0, arg3);
    result
}

/// Calls `0x80007DE0`.
///
/// # Original (untabled)
/// - Address: `0x8071ADF0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80007de0_8071adf0(arg3: u32) -> u32 {
    let result = call1(0x8000_7DE0, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071AE00` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_8071ae00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x544) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0xCC4), platform::rel(0x8060_1CD0u32), 0xC, 0xC8);
            if arg3.wrapping_add(0x544) != 0 {
                if arg3.wrapping_add(0x544) != 0 {
                    call2(0x8016_A030, arg3.wrapping_add(0x544), 0);
                }
            }
        }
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
/// - Address: `0x8071AEB0` (`d_basesNP`), 188 bytes.
pub unsafe fn create_8071aeb0() -> u32 {
    let result = call1(0x8016_28C0, 0x1310);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_8F00u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x8080_8F00u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x544) as usize, platform::rel(0x8080_9180u32));
        let global = read_f32(platform::rel(0x807C_CEF0usize));
        write_f32(result.wrapping_add(0x56C) as usize, global);
        write_f32(result.wrapping_add(0x570) as usize, global);
        write_u32(result.wrapping_add(0x574) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x578) as usize, 0xFF);
        call5(0x802D_C9A0, result.wrapping_add(0xAC4), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x96);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8071AF70` (`d_basesNP`), 128 bytes.
pub unsafe fn destroy_8071af70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x580), platform::rel(0x8060_1CD0u32), 0xC, 0x96);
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

/// Calls `0x800086C0`.
///
/// # Original (untabled)
/// - Address: `0x8071B780` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800086c0_8071b780(arg3: u32) -> u32 {
    let result = call1(0x8000_86C0, arg3);
    result
}

/// Calls `0x800086C0`.
///
/// # Original (untabled)
/// - Address: `0x8071B790` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800086c0_8071b790(arg3: u32) -> u32 {
    let result = call1(0x8000_86C0, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071B7A0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_8071b7a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x544) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0xAC4), platform::rel(0x8060_1CD0u32), 0xC, 0x96);
            if arg3.wrapping_add(0x544) != 0 {
                if arg3.wrapping_add(0x544) != 0 {
                    call2(0x8016_A030, arg3.wrapping_add(0x544), 0);
                }
            }
        }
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
/// - Address: `0x8071B850` (`d_basesNP`), 144 bytes.
pub unsafe fn create_8071b850() -> u32 {
    let result = call1(0x8016_28C0, 0x5B0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7B48);
        call2(0x8007_F7A0, result.wrapping_add(0x3E0), 0x8030_7B48);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_9258u32));
        call2(0x8006_9020, result.wrapping_add(0x4C4), platform::rel(0x8080_9258u32));
        write_u32(result.wrapping_add(0x4E0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x4E4), 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071B9C0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8006ced0_8071b9c0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, stack as u32, arg3);
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call(arg3.wrapping_add(0x7C), local_8, local_c, local_10);
    let global = read_f32(platform::rel(0x807C_CF74usize));
    let method_call = platform::guest_fn!(0x800B_C6B0, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x4E4), arg3.wrapping_add(0x7C), global);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071BB10` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_802dca98_8071bb10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4E4) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4E4), 0x8016_9D20, 0x40, 3);
        }
        call2(0x8006_9060, arg3.wrapping_add(0x4C4), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3E0), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x800BFD80`.
///
/// # Original (untabled)
/// - Address: `0x8071BCE0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_800bfd80_8071bce0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x4A00, field_ac);
    write_f32(this + 0x4A04, field_b0);
    write_f32(this + 0x4A08, field_b4);
    let method_call = platform::guest_fn!(0x800B_FD80, fn(u32, f32, f32) -> u32);
    method_call((this + 0x4C4) as u32, field_b0, field_ac);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071BE00` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_8071be00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4C4) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4E0), platform::rel(0x8071_7CF0u32), 0x2290, 2);
            call2(0x8006_9060, arg3.wrapping_add(0x4C4), 0xFFFF_FFFF);
        }
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3E0), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8071BEB0` (`d_basesNP`), 108 bytes.
pub unsafe fn create_8071beb0() -> u32 {
    let result = call1(0x8016_28C0, 0x440);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_9464u32));
        call2(0x8006_9020, result.wrapping_add(0x394), platform::rel(0x8080_9464u32));
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call1(0x800D_B130, result.wrapping_add(0x3C0));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071C3E0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8071c0d0_8071c3e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_CFE0usize));
    write_f32(this + 0xB4, global);
    call1(platform::rel(0x8071_C0D0usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_CFE4usize));
    let global_3 = read_f32(platform::rel(0x807C_CFE8usize));
    let global_4 = read_f32(platform::rel(0x807C_CFECusize));
    write_f32(this + 0xDC, global_2);
    let global_5 = read_f32(platform::rel(0x807C_CFF0usize));
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    let global_6 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x40A, global_6 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3C0) as u32, this as u32, 0, 1, 0, global_3, global_3, global_4, global_4, global_5);
    call1(0x800D_AE80, (this + 0x3C0) as u32);
    call1(platform::rel(0x8071_C2B0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global_7 = read_f32(platform::rel(0x807C_CFE8usize));
    write_u32(stack + 4, field_4 & 0xF);
    let global_8 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_CFF8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_CFF8usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_9 = read_f32(platform::rel(0x807C_CFECusize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0x434, global_7);
    write_u8(this + 0x438, (field_4 >> 28) as u8);
    write_f32(this + 0x430, (f64::from(global_9) * f64::from(fsubs(local_8, global_8))) as f32);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071C4C0` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_8071c180_8071c4c0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 8, 0);
    write_u32(stack + 4, 0);
    let result = call4(platform::rel(0x8071_C180usize), this as u32, stack as u32, (stack + 8) as u32, (stack + 4) as u32);
    let local_10 = read_u32(stack + 8);
    let local_c = read_u32(stack + 4);
    call3(platform::rel(0x8071_C300usize), this as u32, local_10, local_c);
    if result == 2 {
        let field_434 = read_f32(this + 0x434);
        let global = read_f32(platform::rel(0x807C_CFE4usize));
        let field_430 = read_f32(this + 0x430);
        write_f32(this + 0x434, fadds(f64::from(field_434), f64::from(global)));
        if fadds(f64::from(field_434), f64::from(global)) >= field_430 {
            write_f32(this + 0x434, field_430);
            let object_3c0 = read_u32(this + 0x3C0) as usize;
            let method_2 = read_u32(object_3c0 + 0xC) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32) -> u32);
            method_call((this + 0x3C0) as u32, fadds(f64::from(field_434), f64::from(global)), field_434);
            return 1;
        }
        let local_8 = read_u16(stack) as i16 as u32;
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_0 = read_u32(this);
        write_u16(this + 0x102, field_102.wrapping_sub(local_8) as u16);
        let global_2 = read_u32(0x8042_9D60);
        let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call((stack + 0x18) as u32, (this + 0xAC) as u32, 0x8043_0000, local_8, fadds(f64::from(field_434), f64::from(global)), field_434);
        call5(0x8019_9390, global_2, 0x2BC, field_0, (stack + 0x18) as u32, 0);
    } else {
        let field_434_2 = read_f32(this + 0x434);
        let global_3 = read_f32(platform::rel(0x807C_D000usize));
        let global_4 = read_f32(platform::rel(0x807C_CFE8usize));
        write_f32(this + 0x434, fadds(f64::from(field_434_2), f64::from(global_3)));
        if fadds(f64::from(field_434_2), f64::from(global_3)) <= global_4 {
            write_f32(this + 0x434, global_4);
        } else {
            let field_102_2 = read_u16(this + 0x102) as i16 as u32;
            let field_0_2 = read_u32(this);
            write_u16(this + 0x102, field_102_2.wrapping_sub(0x333) as u16);
            let global_5 = read_u32(0x8042_9D60);
            let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32, f32) -> u32);
            method_call((stack + 0x10) as u32, (this + 0xAC) as u32, fadds(f64::from(field_434_2), f64::from(global_3)), field_434_2);
            call5(0x8019_9390, global_5, 0x2BD, field_0_2, (stack + 0x10) as u32, 0);
        }
    }
    let object_3c0_2 = read_u32(this + 0x3C0) as usize;
    let method = read_u32(object_3c0_2 + 0xC) as usize;
    call1(method, (this + 0x3C0) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071C6E0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_8071c6e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x3C0) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x3C0), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071D3E0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_800edeb0_8071d3e0(this: usize) -> u32 {
    call1(0x800E_DEB0, (this + 0x514) as u32);
    let global = read_u32(0x8042_A100);
    let field_1a484 = read_u32(this + 0x0001_A484);
    call2(0x800E_BB30, global, field_1a484);
    1
}

/// Stores to `+0x1AC90`.
///
/// # Original (untabled)
/// - Address: `0x8071D430` (`d_basesNP`), 12 bytes.
pub unsafe fn set_1ac90_8071d430(this: usize, value1: f32) -> u32 {
    write_f32(this + 0x0001_AC90, value1);
    (this + 0x0002_0000) as u32
}

/// Reads the field at `+0x1AC90`.
///
/// # Original (untabled)
/// - Address: `0x8071D440` (`d_basesNP`), 12 bytes.
pub unsafe fn get_1ac90_8071d440(this: usize) -> f32 {
    let field_1ac90 = read_f32(this + 0x0001_AC90);
    field_1ac90
}

/// Stores 2 fields, starting at `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x8071D450` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_b0_8071d450(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x8082_FFE4usize));
    let global_2 = read_f32(platform::rel(0x8080_9628usize));
    write_f32(this + 0xB0, fadds(f64::from(global), f64::from(global_2)));
    write_u32(platform::rel(0x8082_FFECusize), 0);
    global
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8071D480` (`d_basesNP`), 64 bytes.
pub unsafe fn call_slot_18_8071d480(this: usize) -> u32 {
    let global = read_u32(platform::rel(0x8082_FFECusize));
    if global != 1 {
        return this as u32;
    }
    write_u8(this + 0x0001_ACCC, 1);
    write_u32(platform::rel(0x8082_FFECusize), 2);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_0040u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071D4C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071d4c0() {
}

/// Stores 3 fields, starting at `+0x1AC94`.
///
/// # Original (untabled)
/// - Address: `0x8071D4D0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_1ac94_8071d4d0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_D014usize));
    write_f32(this + 0x0001_AC94, global);
    write_u32(this + 0x0001_A488, 0xFFFF_FFFF);
    write_u32(this + 0x0001_A59C, 0);
    0xFFFF_FFFF
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071DBE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071dbe0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071DFB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071dfb0() {
}

/// Stores 2 fields, starting at `+0x1A488`.
///
/// # Original (untabled)
/// - Address: `0x8071DFC0` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_1a488_8071dfc0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x8080_9628usize));
    let global_2 = read_f32(platform::rel(0x8082_FFE4usize));
    let global_3 = read_f32(platform::rel(0x8080_963Cusize));
    write_u32(this + 0x0001_A488, 0xFFFF_FFFF);
    write_f32(this + 0xB0, fadds(f64::from(fadds(f64::from(global_2), f64::from(global))), f64::from(global_3)));
    fadds(f64::from(global_2), f64::from(global))
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8071E000` (`d_basesNP`), 72 bytes.
pub unsafe fn call_slot_18_8071e000(this: usize) -> u32 {
    let field_1a488 = read_u32(this + 0x0001_A488);
    let global = read_u32(platform::rel(0x8080_9648usize));
    if (field_1a488 as i32) < (global as i32) {
        let global_2 = read_u32(platform::rel(0x8082_FFECusize));
        if global_2 != 3 {
            return this as u32;
        }
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call3(method, (this + 0x394) as u32, platform::rel(0x8083_0100u32), field_1a488);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071E050` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071e050() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071E450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071e450() {
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071E460` (`d_basesNP`), 476 bytes.
pub unsafe fn step_through_802dca98_8071e460(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x0001_ACA8), platform::rel(0x8060_1CD0u32), 0xC, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x0001_A5A0), platform::rel(0x8065_7200u32), 0x128, 6);
        call4(0x802D_CA98, arg3.wrapping_add(0x0001_A540), 0x8016_76A0, 0x2C, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x0001_A4C0), 0x8016_9D20, 0x40, 2);
        call2(0x8006_9060, arg3.wrapping_add(0x0001_A49C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x514) != 0 {
            if arg3.wrapping_add(0xD3F0) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0xD730), platform::rel(0x8064_6C90u32), 4, 0x14);
                call4(0x802D_CA98, arg3.wrapping_add(0xD6E0), platform::rel(0x8064_6C90u32), 4, 0x14);
                call4(0x802D_CA98, arg3.wrapping_add(0xD578), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
                if arg3.wrapping_add(0xD3F0) != 0 {
                    if arg3.wrapping_add(0xD3F0) != 0 {
                        call2(0x8016_A030, arg3.wrapping_add(0xD3F0), 0);
                    }
                }
            }
            if arg3.wrapping_add(0x554) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x59C), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
                if arg3.wrapping_add(0x554) != 0 {
                    if arg3.wrapping_add(0x554) != 0 {
                        call2(0x8016_A030, arg3.wrapping_add(0x554), 0);
                    }
                }
            }
            call2(0x8006_9060, arg3.wrapping_add(0x530), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x514), 0xFFFF_FFFF);
        }
        if arg3.wrapping_add(0x3D0) != 0 {
            call2(0x8016_76A0, arg3.wrapping_add(0x49C), 0xFFFF_FFFF);
            call2(0x8016_76A0, arg3.wrapping_add(0x470), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x430), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        }
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071E640` (`d_basesNP`), 1116 bytes.
pub unsafe fn step_through_8015f7c0_8071e640() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_u32(platform::rel(0x8080_9810usize));
    let global_3 = read_u32(platform::rel(0x8080_9814usize));
    let global_4 = read_u32(platform::rel(0x8080_9818usize));
    let global_5 = read_f32(0x8037_7DD0);
    let global_6 = read_f32(0x8037_7DCC);
    let global_7 = read_u32(platform::rel(0x8080_981Cusize));
    let global_8 = read_u32(platform::rel(0x8080_9820usize));
    let global_9 = read_u32(platform::rel(0x8080_9824usize));
    let global_10 = read_u32(platform::rel(0x8080_9828usize));
    let global_11 = read_u32(platform::rel(0x8080_982Cusize));
    let global_12 = read_u32(platform::rel(0x8080_9830usize));
    write_f32(platform::rel(0x8082_FFE0usize), global);
    write_f32(platform::rel(0x8082_FFE4usize), global_6);
    write_f32(platform::rel(0x8082_FFE8usize), global_5);
    write_u32(stack + 0x9C, global_2);
    write_u32(stack + 0xA0, global_3);
    write_u32(stack + 0xA4, global_4);
    write_u32(stack + 0xA8, global_7);
    write_u32(stack + 0xAC, global_8);
    write_u32(stack + 0xB0, global_9);
    write_u32(stack + 0xB4, global_10);
    write_u32(stack + 0xB8, global_11);
    write_u32(stack + 0xBC, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x8083_0000u32), platform::rel(0x8080_98C4u32), platform::rel(0x8080_9828u32), global_11, global_10, global_9, global_8, global_7, global_6, global);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    write_u32(platform::rel(0x8083_0000usize), platform::rel(0x8080_9950u32));
    write_u32(platform::rel(0x8083_000Cusize), local_bc);
    write_u32(platform::rel(0x8083_0010usize), local_c0);
    write_u32(platform::rel(0x8083_0014usize), local_c4);
    write_u32(platform::rel(0x8083_0018usize), local_b0);
    write_u32(platform::rel(0x8083_001Cusize), local_b4);
    write_u32(platform::rel(0x8083_0020usize), local_b8);
    write_u32(platform::rel(0x8083_0024usize), local_a4);
    write_u32(platform::rel(0x8083_0028usize), local_a8);
    write_u32(platform::rel(0x8083_002Cusize), local_ac);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0000u32), platform::rel(0x8071_EAA0u32), platform::rel(0x8082_FFF0u32), local_a8, local_a4, local_b8, local_b4, local_b0);
    let global_13 = read_u32(platform::rel(0x8080_9834usize));
    let global_14 = read_u32(platform::rel(0x8080_9838usize));
    let global_15 = read_u32(platform::rel(0x8080_983Cusize));
    let global_16 = read_u32(platform::rel(0x8080_9840usize));
    let global_17 = read_u32(platform::rel(0x8080_9844usize));
    let global_18 = read_u32(platform::rel(0x8080_9848usize));
    let global_19 = read_u32(platform::rel(0x8080_984Cusize));
    let global_20 = read_u32(platform::rel(0x8080_9850usize));
    let global_21 = read_u32(platform::rel(0x8080_9854usize));
    write_u32(stack + 0x78, global_13);
    write_u32(stack + 0x7C, global_14);
    write_u32(stack + 0x80, global_15);
    write_u32(stack + 0x84, global_16);
    write_u32(stack + 0x88, global_17);
    write_u32(stack + 0x8C, global_18);
    write_u32(stack + 0x90, global_19);
    write_u32(stack + 0x94, global_20);
    write_u32(stack + 0x98, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0040u32), platform::rel(0x8080_98E0u32), platform::rel(0x8080_984Cu32), global_20, global_19, global_18, global_17, global_16);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    write_u32(platform::rel(0x8083_0040usize), platform::rel(0x8080_9950u32));
    write_u32(platform::rel(0x8083_004Cusize), local_98);
    write_u32(platform::rel(0x8083_0050usize), local_9c);
    write_u32(platform::rel(0x8083_0054usize), local_a0);
    write_u32(platform::rel(0x8083_0058usize), local_8c);
    write_u32(platform::rel(0x8083_005Cusize), local_90);
    write_u32(platform::rel(0x8083_0060usize), local_94);
    write_u32(platform::rel(0x8083_0064usize), local_80);
    write_u32(platform::rel(0x8083_0068usize), local_84);
    write_u32(platform::rel(0x8083_006Cusize), local_88);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0040u32), platform::rel(0x8071_EAA0u32), platform::rel(0x8083_0030u32), local_84, local_80, local_94, local_90, local_8c);
    let global_22 = read_u32(platform::rel(0x8080_9858usize));
    let global_23 = read_u32(platform::rel(0x8080_985Cusize));
    let global_24 = read_u32(platform::rel(0x8080_9860usize));
    let global_25 = read_u32(platform::rel(0x8080_9864usize));
    let global_26 = read_u32(platform::rel(0x8080_9868usize));
    let global_27 = read_u32(platform::rel(0x8080_986Cusize));
    let global_28 = read_u32(platform::rel(0x8080_9870usize));
    let global_29 = read_u32(platform::rel(0x8080_9874usize));
    let global_30 = read_u32(platform::rel(0x8080_9878usize));
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    write_u32(stack + 0x6C, global_28);
    write_u32(stack + 0x70, global_29);
    write_u32(stack + 0x74, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0080u32), platform::rel(0x8080_98FCu32), platform::rel(0x8080_9870u32), global_29, global_28, global_27, global_26, global_25);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    write_u32(platform::rel(0x8083_0080usize), platform::rel(0x8080_9950u32));
    write_u32(platform::rel(0x8083_008Cusize), local_74);
    write_u32(platform::rel(0x8083_0090usize), local_78);
    write_u32(platform::rel(0x8083_0094usize), local_7c);
    write_u32(platform::rel(0x8083_0098usize), local_68);
    write_u32(platform::rel(0x8083_009Cusize), local_6c);
    write_u32(platform::rel(0x8083_00A0usize), local_70);
    write_u32(platform::rel(0x8083_00A4usize), local_5c);
    write_u32(platform::rel(0x8083_00A8usize), local_60);
    write_u32(platform::rel(0x8083_00ACusize), local_64);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0080u32), platform::rel(0x8071_EAA0u32), platform::rel(0x8083_0070u32), local_60, local_5c, local_70, local_6c, local_68);
    let global_31 = read_u32(platform::rel(0x8080_987Cusize));
    let global_32 = read_u32(platform::rel(0x8080_9880usize));
    let global_33 = read_u32(platform::rel(0x8080_9884usize));
    let global_34 = read_u32(platform::rel(0x8080_9888usize));
    let global_35 = read_u32(platform::rel(0x8080_988Cusize));
    let global_36 = read_u32(platform::rel(0x8080_9890usize));
    let global_37 = read_u32(platform::rel(0x8080_9894usize));
    let global_38 = read_u32(platform::rel(0x8080_9898usize));
    let global_39 = read_u32(platform::rel(0x8080_989Cusize));
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    write_u32(stack + 0x48, global_37);
    write_u32(stack + 0x4C, global_38);
    write_u32(stack + 0x50, global_39);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_00C0u32), platform::rel(0x8080_9918u32), platform::rel(0x8080_9894u32), global_38, global_37, global_36, global_35, global_34);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    write_u32(platform::rel(0x8083_00C0usize), platform::rel(0x8080_9950u32));
    write_u32(platform::rel(0x8083_00CCusize), local_50);
    write_u32(platform::rel(0x8083_00D0usize), local_54);
    write_u32(platform::rel(0x8083_00D4usize), local_58);
    write_u32(platform::rel(0x8083_00D8usize), local_44);
    write_u32(platform::rel(0x8083_00DCusize), local_48);
    write_u32(platform::rel(0x8083_00E0usize), local_4c);
    write_u32(platform::rel(0x8083_00E4usize), local_38);
    write_u32(platform::rel(0x8083_00E8usize), local_3c);
    write_u32(platform::rel(0x8083_00ECusize), local_40);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_00C0u32), platform::rel(0x8071_EAA0u32), platform::rel(0x8083_00B0u32), local_3c, local_38, local_4c, local_48, local_44);
    let global_40 = read_u32(platform::rel(0x8080_98A0usize));
    let global_41 = read_u32(platform::rel(0x8080_98A4usize));
    let global_42 = read_u32(platform::rel(0x8080_98A8usize));
    let global_43 = read_u32(platform::rel(0x8080_98ACusize));
    let global_44 = read_u32(platform::rel(0x8080_98B0usize));
    let global_45 = read_u32(platform::rel(0x8080_98B4usize));
    let global_46 = read_u32(platform::rel(0x8080_98B8usize));
    let global_47 = read_u32(platform::rel(0x8080_98BCusize));
    let global_48 = read_u32(platform::rel(0x8080_98C0usize));
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    write_u32(stack + 0x24, global_46);
    write_u32(stack + 0x28, global_47);
    write_u32(stack + 0x2C, global_48);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0100u32), platform::rel(0x8080_9934u32), platform::rel(0x8080_98B8u32), global_47, global_46, global_45, global_44, global_43);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    write_u32(platform::rel(0x8083_0100usize), platform::rel(0x8080_9950u32));
    write_u32(platform::rel(0x8083_010Cusize), local_2c);
    write_u32(platform::rel(0x8083_0110usize), local_30);
    write_u32(platform::rel(0x8083_0114usize), local_34);
    write_u32(platform::rel(0x8083_0118usize), local_20);
    write_u32(platform::rel(0x8083_011Cusize), local_24);
    write_u32(platform::rel(0x8083_0120usize), local_28);
    write_u32(platform::rel(0x8083_0124usize), local_14);
    write_u32(platform::rel(0x8083_0128usize), local_18);
    write_u32(platform::rel(0x8083_012Cusize), local_1c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8083_0100u32), platform::rel(0x8071_EAA0u32), platform::rel(0x8083_00F0u32), local_18, local_14, local_28, local_24, local_20);
    let global_49 = u32::from(read_u8(platform::rel(0x8083_0130usize)));
    let chosen: u32;
    if (global_49 as i8 as u32) == 0 {
        let global_50 = read_f32(platform::rel(0x807C_D014usize));
        let global_51 = read_f32(platform::rel(0x807C_D034usize));
        let global_52 = read_f32(platform::rel(0x807C_D038usize));
        write_f32(stack, global_50);
        write_f32(stack + 4, global_51);
        write_f32(stack + 8, global_52);
        write_f32(platform::rel(0x8080_9624usize), global_50);
        write_f32(platform::rel(0x8080_9628usize), global_51);
        write_f32(platform::rel(0x8080_962Cusize), global_52);
        write_u8(platform::rel(0x8083_0130usize), 1);
        chosen = platform::rel(0x8080_9620u32);
    } else {
        chosen = result_10;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071EB00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8071eb00(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8071EB90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8071eb90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8071ECE0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8071ece0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071F530` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_8071edb0_8071f530(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D080usize));
    let global_2 = read_f32(platform::rel(0x807C_D050usize));
    let global_3 = read_f32(platform::rel(0x807C_D094usize));
    let global_4 = read_f32(platform::rel(0x807C_D098usize));
    let global_5 = read_f32(platform::rel(0x807C_D09Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_5);
    let method_call = platform::guest_fn!(platform::rel(0x8071_EDB0usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_4, global_3, global_2, global);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x10, 0x4330_0000);
    let global_6 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_D0A8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_D0A8usize) + 4)));
    write_u32(stack + 0x14, field_4.rotate_left(4) & 0x70);
    let global_7 = read_f32(platform::rel(0x807C_D0A0usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_8 = read_f32(platform::rel(0x807C_D0A4usize));
    let global_9 = read_f32(platform::rel(0x807C_D080usize));
    write_f32(this + 0x554, fsubs(f64::from(fsubs(local_18, global_6)), f64::from(global_7)));
    write_f32(stack, global_9);
    write_f32(stack + 4, (f64::from(fsubs(local_18, global_6)) * f64::from(global_8)) as f32);
    write_f32(stack + 8, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8071_EEE0usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, stack as u32, global_9, fsubs(f64::from(fsubs(local_18, global_6)), f64::from(global_7)), global_6 as f32);
    let global_10 = read_f32(platform::rel(0x807C_D098usize));
    let method_call = platform::guest_fn!(platform::rel(0x8071_F120usize), fn(u32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(global_10), f64::from(fsubs(local_18, global_6))));
    call1(platform::rel(0x8071_F290usize), this as u32);
    call2(0x8016_A000, (this + 0x3B4) as u32, (this + 0x42C) as u32);
    call1(platform::rel(0x8071_F050usize), this as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071F7E0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_802dca98_8071f7e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x434), platform::rel(0x8066_91D0u32), 0x60, 3);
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
/// - Address: `0x8071F880` (`d_basesNP`), 184 bytes.
pub unsafe fn create_8071f880() -> u32 {
    let result = call1(0x8016_28C0, 0x7A8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_9B28u32));
        call2(0x8006_9020, result.wrapping_add(0x698), platform::rel(0x8080_9B28u32));
        write_u32(result.wrapping_add(0x6B4) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x6B8));
        call1(0x8016_9CD0, result.wrapping_add(0x6F8));
        write_u32(result.wrapping_add(0x738) as usize, 0);
        write_u32(result.wrapping_add(0x73C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x740) as usize, 0);
        write_u32(result.wrapping_add(0x744) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x748));
        write_u32(result.wrapping_add(0x73C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x764) as usize, 0);
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071F950` (`d_basesNP`), 336 bytes.
pub unsafe fn step_through_8071fc40_8071f950(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_D0BCusize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xB4, global);
    write_u8(this + 0x7A5, 0);
    write_u32(this + 0x79C, field_4 & 3);
    call1(platform::rel(0x8071_FC40usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_D0C0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x807C_D0C4usize));
    let global_4 = read_f32(platform::rel(0x807C_D0C8usize));
    let global_5 = read_f32(platform::rel(0x807C_D0CCusize));
    let global_6 = read_f32(platform::rel(0x807C_D0D0usize));
    write_f32(this + 0x790, field_ac);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0x794, field_b0);
    write_f32(this + 0x798, field_b4);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0x784, global_2);
    write_f32(this + 0x788, global_2);
    write_f32(this + 0x78C, global_2);
    write_f32(this + 0x768, global_3);
    write_f32(this + 0x76C, global_4);
    write_f32(this + 0x770, global_5);
    write_f32(this + 0x774, global_6);
    write_u32(this + 0x778, 0x8002_0BF0);
    write_u32(this + 0x77C, 0x8002_0E70);
    write_u32(this + 0x780, 0x8002_1010);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x768) as u32, 3, field_38f, (this + 0x784) as u32, 0x8002_1010, 0x8002_0E70, global_5, global_4, global_3, global_2, field_b4, field_b0, field_ac);
    write_u32(this + 0x604, 0x260);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x8083_0144u32));
    call1(0x8007_F900, (this + 0x534) as u32);
    write_u32(this + 0x134, 1);
    let field_b0_2 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32) -> u32);
    method_call(this as u32, field_b0_2);
    write_u8(this + 0x68A, 0);
    call1(platform::rel(0x8071_FB10usize), this as u32);
    let global_7 = read_f32(platform::rel(0x807C_D0D0usize));
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_7);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071FF80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071ff80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071FF90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071ff90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8071FFA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8071ffa0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8071FFB0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_801676a0_8071ffb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x73C), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x6F8), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x6B8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x698), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x534), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807202F0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_807203d0_807202f0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8072_03D0usize), field_30);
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
/// - Address: `0x80720540` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80720540(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80720690` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80720690() -> u32 {
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x807206A0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80162510_807206a0() -> u32 {
    let global = read_u32(platform::rel(0x8083_01F8usize));
    if global != 0 {
        call1(0x8016_2510, global);
        write_u32(platform::rel(0x8083_01F8usize), 0);
    }
    1
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x807206F0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_807206f0(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 2);
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807207C0` (`d_basesNP`), 100 bytes.
pub unsafe fn destroy_807207c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80720830` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_80720830(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x18) != 0 {
            call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80720910` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_b4_80720910(this: usize) -> u32 {
    write_u8(this + 0xB4, 0);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80720950` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80720950(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80720960` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80720960() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80720970` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80720970() -> u32 {
    1
}

/// Calls `0x807209B0`.
///
/// # Original (untabled)
/// - Address: `0x80720A60` (`d_basesNP`), 36 bytes.
pub unsafe fn call_807209b0_80720a60(this: usize) -> u32 {
    write_u32(this + 0xB0, 0);
    write_u32(this + 0xAC, 0);
    let global = u32::from(read_u8(0x8042_A21E));
    if global == 0 {
        return this as u32;
    }
    let result = call1(platform::rel(0x8072_09B0usize), this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80720B20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80720b20() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80720B30` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80720b30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80720B90` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8015f9f0_80720b90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80720C10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80720c10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80720C20` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80720c20(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80720C80` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80720c80(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80720C90` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80720c90(this: usize) -> u32 {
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
/// - Address: `0x80720CB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80720cb0(this: usize) -> u32 {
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
/// - Address: `0x80720CD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80720cd0(this: usize) -> u32 {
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
/// - Address: `0x80720CF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80720cf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80720D00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80720d00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80720D10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80720d10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80720D20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80720d20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80720D30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80720d30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80720D40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80720d40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80720D50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80720d50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80720D60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80720d60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80720F60` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80720f60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80720FF0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80720ff0() -> u32 {
    let result = call1(0x8016_28C0, 0x650);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8072_1030usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80721100` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80721100(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807211F0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_807211f0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x28C) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x290) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8083_020Cu32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x1C) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807212A0` (`d_basesNP`), 20 bytes.
pub unsafe fn copy_into_0_807212a0(this: usize, arg4: usize) -> f32 {
    let field_614 = read_f32(arg4 + 0x614);
    let field_610 = read_f32(arg4 + 0x610);
    write_f32(this, field_610);
    write_f32(this + 4, field_614);
    field_614
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807212C0` (`d_basesNP`), 348 bytes.
pub unsafe fn step_through_800690c0_807212c0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x8080_A218u32), platform::rel(0x8080_A208u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x8080_A218u32));
    write_u32(stack + 8, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4BD0, (this + 0x544) as u32);
    call2(0x8016_A000, (this + 0x544) as u32, (this + 0x644) as u32);
    let result_7 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A220u32));
    write_u32(stack, result_7);
    write_u32(stack + 4, result_3);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    let result_9 = call2(0x8023_A200, (this + 0x540) as u32, platform::rel(0x8080_A22Cu32));
    write_u32(this + 0x5BC, result_9);
    write_u32(stack + 0x10, result_9);
    write_u32(stack + 0x14, result_3);
    call6(0x8016_6830, (this + 0x5C0) as u32, (stack + 0x14) as u32, (stack + 0x10) as u32, (this + 0x524) as u32, 0, 1);
    let field_5bc = read_u32(this + 0x5BC);
    write_u32(stack + 0xC, field_5bc);
    call5(0x8016_6BD0, (this + 0x5C0) as u32, (this + 0x544) as u32, (stack + 0xC) as u32, 0, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x18) as usize;
    call2(method, (this + 0x544) as u32, (this + 0x5C0) as u32);
    let result_13 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_13
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80721420` (`d_basesNP`), 308 bytes.
pub unsafe fn step_through_801c0bd0_80721420(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_D12Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x5EC, field_ac);
    write_f32(this + 0x5F0, field_b0);
    write_f32(this + 0x5F4, field_b4);
    write_f32(this + 0x5F8, field_ac);
    write_f32(this + 0x5FC, field_b0);
    write_f32(this + 0x600, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call1(platform::rel(0x8072_1790usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_D130usize));
    write_f32(this + 0x618, global_2);
    write_f32(this + 0x614, global_2);
    write_f32(this + 0x610, global_2);
    write_f32(this + 0x624, global_2);
    write_f32(this + 0x620, global_2);
    write_f32(this + 0x61C, global_2);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_D108u32), platform::rel(0x807C_D0F8u32), platform::rel(0x807C_D118u32));
    let global_3 = read_f32(platform::rel(0x807C_D130usize));
    let global_4 = read_f32(platform::rel(0x807C_D134usize));
    let global_5 = read_f32(platform::rel(0x807C_D0DCusize));
    let global_6 = read_f32(platform::rel(0x807C_D0E0usize));
    let field_5f8 = read_f32(this + 0x5F8);
    let field_5fc = read_f32(this + 0x5FC);
    let field_120 = read_u32(this + 0x120);
    write_f32(this + 0xAC, fadds(f64::from(field_5f8), f64::from((f64::from(global_4) * f64::from(global_5)) as f32)));
    write_f32(this + 0xB0, fadds(f64::from(field_5fc), f64::from((f64::from(global_4) * f64::from(global_6)) as f32)));
    write_f32(this + 0x630, global_3);
    write_f32(this + 0x62C, global_3);
    write_f32(this + 0x628, global_3);
    write_u8(this + 0x635, 0);
    write_u8(this + 0x634, 0);
    write_u32(this + 0x638, 0);
    write_u32(this + 0x63C, 0);
    write_u8(this + 0x640, 0);
    write_u32(this + 0x380, 3);
    write_u32(this + 0x120, field_120 | 8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80721560` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80095240_80721560(arg3: u32) -> u32 {
    let result = call1(0x8009_5240, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        call1(platform::rel(0x8072_17B0usize), arg3);
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807215B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_807215b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80721680` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_807219f0_80721680(this: usize, arg4: u32) -> u32 {
    if arg4 == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x294) as usize;
        call1(method, this as u32);
        call1(platform::rel(0x8072_19F0usize), this as u32);
    }
    let result_3 = call2(0x8009_5480, this as u32, arg4);
    result_3
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x80721740` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8192_80721740() -> u32 {
    0x2000
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80721750` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80721750(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80721780` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80721780() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80721C50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80721c50() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80721C60` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8006cde0_80721c60(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    call1(method_2, (this + 0x544) as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_3 = read_u32(object_5c0 + 0x14) as usize;
    call1(method_3, (this + 0x5C0) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x807C_D130usize));
        write_f32(this + 0xEC, global);
    }
    let result_6 = call1(0x8016_9020, (this + 0x584) as u32);
    let chosen: u32;
    if result_6 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_7 = call2(method, this as u32, platform::rel(0x8083_0250u32));
        chosen = result_7;
    } else {
        chosen = result_6;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80721E10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80721e10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80722100` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80722100() {
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x807222B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_807222b0() -> u32 {
    0x800
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807222C0` (`d_basesNP`), 664 bytes.
pub unsafe fn step_through_80721020_807222c0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_A560usize));
    let global_2 = read_u32(platform::rel(0x8080_A564usize));
    let global_3 = read_u32(platform::rel(0x8080_A568usize));
    let global_4 = read_u32(platform::rel(0x8080_A56Cusize));
    let global_5 = read_u32(platform::rel(0x8080_A570usize));
    let global_6 = read_u32(platform::rel(0x8080_A574usize));
    let global_7 = read_u32(platform::rel(0x8080_A578usize));
    let global_8 = read_u32(platform::rel(0x8080_A57Cusize));
    let global_9 = read_u32(platform::rel(0x8080_A580usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8072_1020usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8080_A578u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8083_020Cu32), platform::rel(0x8080_A5CCu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0218usize), local_68);
    write_u32(platform::rel(0x8083_021Cusize), local_6c);
    write_u32(platform::rel(0x8083_0220usize), local_70);
    write_u32(platform::rel(0x8083_0224usize), local_5c);
    write_u32(platform::rel(0x8083_0228usize), local_60);
    write_u32(platform::rel(0x8083_022Cusize), local_64);
    write_u32(platform::rel(0x8083_0230usize), local_50);
    write_u32(platform::rel(0x8083_0234usize), local_54);
    write_u32(platform::rel(0x8083_0238usize), local_58);
    write_u32(platform::rel(0x8083_020Cusize), platform::rel(0x8080_A650u32));
    write_u32(platform::rel(0x8083_023Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_020Cu32), platform::rel(0x8072_25C0u32), platform::rel(0x8083_0200u32), platform::rel(0x8080_A650u32), local_54, local_50, local_64, local_60);
    let global_10 = read_u32(platform::rel(0x8080_A584usize));
    let global_11 = read_u32(platform::rel(0x8080_A588usize));
    let global_12 = read_u32(platform::rel(0x8080_A58Cusize));
    let global_13 = read_u32(platform::rel(0x8080_A590usize));
    let global_14 = read_u32(platform::rel(0x8080_A594usize));
    let global_15 = read_u32(platform::rel(0x8080_A598usize));
    let global_16 = read_u32(platform::rel(0x8080_A59Cusize));
    let global_17 = read_u32(platform::rel(0x8080_A5A0usize));
    let global_18 = read_u32(platform::rel(0x8080_A5A4usize));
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
    method_call(platform::rel(0x8083_0250u32), platform::rel(0x8080_A5F8u32), platform::rel(0x8080_A59Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0250usize), platform::rel(0x8080_A684u32));
    write_u32(platform::rel(0x8083_025Cusize), local_44);
    write_u32(platform::rel(0x8083_0260usize), local_48);
    write_u32(platform::rel(0x8083_0264usize), local_4c);
    write_u32(platform::rel(0x8083_0268usize), local_38);
    write_u32(platform::rel(0x8083_026Cusize), local_3c);
    write_u32(platform::rel(0x8083_0270usize), local_40);
    write_u32(platform::rel(0x8083_0274usize), local_2c);
    write_u32(platform::rel(0x8083_0278usize), local_30);
    write_u32(platform::rel(0x8083_027Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0250u32), platform::rel(0x8072_2560u32), platform::rel(0x8083_0240u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_A5A8usize));
    let global_20 = read_u32(platform::rel(0x8080_A5ACusize));
    let global_21 = read_u32(platform::rel(0x8080_A5B0usize));
    let global_22 = read_u32(platform::rel(0x8080_A5B4usize));
    let global_23 = read_u32(platform::rel(0x8080_A5B8usize));
    let global_24 = read_u32(platform::rel(0x8080_A5BCusize));
    let global_25 = read_u32(platform::rel(0x8080_A5C0usize));
    let global_26 = read_u32(platform::rel(0x8080_A5C4usize));
    let global_27 = read_u32(platform::rel(0x8080_A5C8usize));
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
    method_call(platform::rel(0x8083_0290u32), platform::rel(0x8080_A624u32), platform::rel(0x8080_A5C0u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0290usize), platform::rel(0x8080_A684u32));
    write_u32(platform::rel(0x8083_029Cusize), local_20);
    write_u32(platform::rel(0x8083_02A0usize), local_24);
    write_u32(platform::rel(0x8083_02A4usize), local_28);
    write_u32(platform::rel(0x8083_02A8usize), local_14);
    write_u32(platform::rel(0x8083_02ACusize), local_18);
    write_u32(platform::rel(0x8083_02B0usize), local_1c);
    write_u32(platform::rel(0x8083_02B4usize), global_19);
    write_u32(platform::rel(0x8083_02B8usize), local_c);
    write_u32(platform::rel(0x8083_02BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x8083_0290u32), platform::rel(0x8072_2560u32), platform::rel(0x8083_0280u32), local_c, global_19, local_1c, local_18, local_14);
    result_7
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80722620` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80722700_80722620(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8072_2700usize), field_30);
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
/// - Address: `0x80722870` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80722870(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807229F0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_807229f0(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80722A80` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80722a80(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2B0) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x2B4) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8083_02CCu32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x1C) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Calls `0x801C0BD0`.
///
/// # Original (untabled)
/// - Address: `0x80722BF0` (`d_basesNP`), 124 bytes.
pub unsafe fn call_801c0bd0_80722bf0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_D16Cusize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_f32(this + 0x5BC, field_ac);
    write_f32(this + 0x5C0, field_b0);
    write_f32(this + 0x5C4, field_b4);
    write_u8(this + 0x5C8, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_u16(this + 0x104, 0);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, 0x8042_C1A4, platform::rel(0x807D_0000u32), 0, field_ac, field_b0, field_b4);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80722C70` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80722de0_80722c70(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    call1(platform::rel(0x8072_2DE0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B8) as usize;
    call1(method, this as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80722CD0` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_80170980_80722cd0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_5c8 = u32::from(read_u8(this + 0x5C8));
    let chosen: u32;
    if field_5c8 != 0 {
        let field_7c = read_f32(this + 0x7C);
        write_f32(stack + 0x1C, field_7c);
        let field_8c = read_f32(this + 0x8C);
        write_f32(stack + 0x20, field_8c);
        let field_9c = read_f32(this + 0x9C);
        write_f32(stack + 0x24, field_9c);
        let field_80 = read_f32(this + 0x80);
        write_f32(stack + 0x10, field_80);
        let field_90 = read_f32(this + 0x90);
        write_f32(stack + 0x14, field_90);
        let field_a0 = read_f32(this + 0xA0);
        write_f32(stack + 0x18, field_a0);
        let field_84 = read_f32(this + 0x84);
        write_f32(stack + 4, field_84);
        let field_94 = read_f32(this + 0x94);
        write_f32(stack + 8, field_94);
        let field_a4 = read_f32(this + 0xA4);
        write_f32(stack + 0xC, field_a4);
        call1(0x8017_0980, (stack + 0x1C) as u32);
        call1(0x8017_0980, (stack + 0x10) as u32);
        call1(0x8017_0980, (stack + 4) as u32);
        let local_24 = read_f32(stack + 0x1C);
        write_f32(this + 0x7C, local_24);
        let field_102 = u32::from(read_u16(this + 0x102));
        let local_28 = read_f32(stack + 0x20);
        write_f32(this + 0x8C, local_28);
        let local_2c = read_f32(stack + 0x24);
        write_f32(this + 0x9C, local_2c);
        let local_18 = read_f32(stack + 0x10);
        write_f32(this + 0x80, local_18);
        let local_1c = read_f32(stack + 0x14);
        write_f32(this + 0x90, local_1c);
        let local_20 = read_f32(stack + 0x18);
        write_f32(this + 0xA0, local_20);
        let local_c = read_f32(stack + 4);
        write_f32(this + 0x84, local_c);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0x94, local_10);
        let local_14 = read_f32(stack + 0xC);
        write_f32(this + 0xA4, local_14);
        write_u16(stack, field_102 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        let result_6 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        chosen = result_6;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x80722F00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8192_80722f00() -> u32 {
    0x2000
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80722F10` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_14_80722f10(this: usize) -> u32 {
    let field_5c8 = u32::from(read_u8(this + 0x5C8));
    if field_5c8 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80722F50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80722f50() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80722F60` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80096240_80722f60(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D170usize));
    write_f32(this + 0x114, global);
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result as u8);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A6E0u32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global_2 = read_f32(platform::rel(0x807C_D174usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_D16Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_3);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    0x8042_C1A4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80723010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80723010() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80723020` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80723020(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723030` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_80096240_80723030(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result as u8);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A6ECu32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x807C_D174usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_D16Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x584) as u32, global_2);
    write_u32(this + 0x360, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807230C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807230c0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807230D0` (`d_basesNP`), 344 bytes.
pub unsafe fn step_through_80162d50_807230d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method_2, (this + 0x544) as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_2 = call2(0x8016_2D50, 0x1B, 0);
            let chosen_2: u32;
            if result_2 != 0 {
                let object_394 = read_u32(result_2.wrapping_add(0x394) as usize) as usize;
                let method = read_u32(object_394 + 0x28) as usize;
                let result_3 = call1(method, result_2.wrapping_add(0x394));
                let vtable = read_u32(result_3 as usize) as usize;
                let method_4 = read_u32(vtable + 0x14) as usize;
                let result_4 = call2(method_4, result_3, platform::rel(0x8082_CAC4u32));
                if result_4 != 0 {
                    let field_360_2 = read_u32(this + 0x360);
                    let global = u32::from(read_u16(platform::rel(0x807C_D16Ausize)));
                    write_u16(this + 0x500, global as u16);
                    write_u32(this + 0x360, field_360_2.wrapping_add(1));
                    return field_360_2;
                }
                chosen_2 = result_4;
            } else {
                chosen_2 = result_2;
            }
            return chosen_2;
        }
        if field_360 == 3 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_3: u32;
            if field_500 == 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60 + 0xD4) as usize;
                let result_5 = call2(method_3, this as u32, platform::rel(0x8083_038Cu32));
                chosen_3 = result_5;
            } else {
                chosen_3 = result;
            }
            return chosen_3;
        }
        chosen = result;
    } else {
        let result_6 = call1(0x8016_9020, (this + 0x584) as u32);
        if result_6 != 0 {
            let result_7 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A6F8u32));
            write_u32(stack, result_7);
            call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
            let global_2 = read_f32(platform::rel(0x807C_D174usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
            let global_3 = read_f32(platform::rel(0x807C_D16Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x584) as u32, global_3);
            let field_360_3 = read_u32(this + 0x360);
            write_u32(this + 0x360, field_360_3.wrapping_add(1));
            return field_360_3;
        }
        chosen = result_6;
    }
    chosen
}

/// Calls the virtual method in slot `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x80723230` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28c_80723230(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x28C) as usize;
    let result = call1(method, this as u32);
    result
}
