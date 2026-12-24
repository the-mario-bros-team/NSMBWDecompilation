//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A48A0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_80166a70_807a48a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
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
/// - Address: `0x807A4E40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807a4e40(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807A4ED0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807a4ed0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5020` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_8008c3e0_807a5020(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x38D, ((field_4 >> 4) & 0xF) as u8);
    write_u32(this + 0x3CC, field_4 & 0xF);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let field_120f = u32::from(read_u8(pointer + 0x120F));
    write_u8(this + 0x349, field_120f as u8);
    call4(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807D_04D4u32), pointer as u32);
    let field_3cc = read_u32(this + 0x3CC);
    if field_3cc == 0 {
        write_u8(this + 0x175, 0x14);
        let global = read_f32(platform::rel(0x807D_04D0usize));
        let global_2 = read_f32(platform::rel(0x807D_04F8usize));
        let global_3 = read_f32(platform::rel(0x807D_04FCusize));
        write_u32(this + 0x3D0, 0);
        write_f32(this + 0x320, global);
        write_f32(this + 0x324, global);
        write_f32(this + 0x318, global_2);
        write_f32(this + 0x31C, global_2);
        write_f32(this + 0x328, global_3);
        write_f32(this + 0x32C, global_3);
        let object_3b0 = read_u32(this + 0x3B0) as usize;
        let method_3 = read_u32(object_3b0 + 8) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x3B0) as u32, (this + 0x394) as u32, 2, global_2, global);
        return 1;
    }
    if field_3cc == 1 {
        write_u8(this + 0x175, 0x15);
        let global_4 = read_f32(platform::rel(0x807D_04D0usize));
        let global_5 = read_f32(platform::rel(0x807D_04F8usize));
        let global_6 = read_f32(platform::rel(0x807D_04FCusize));
        write_u32(this + 0x3D0, 0);
        write_f32(this + 0x320, global_4);
        write_f32(this + 0x324, global_4);
        write_f32(this + 0x318, global_5);
        write_f32(this + 0x31C, global_5);
        write_f32(this + 0x328, global_6);
        write_f32(this + 0x32C, global_6);
        let object_3b0_2 = read_u32(this + 0x3B0) as usize;
        let method_2 = read_u32(object_3b0_2 + 8) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x3B0) as u32, (this + 0x394) as u32, 2, global_5, global_4);
        return 1;
    }
    let global_7 = read_f32(platform::rel(0x807D_04D0usize));
    let global_8 = read_f32(platform::rel(0x807D_04F8usize));
    let global_9 = read_f32(platform::rel(0x807D_04FCusize));
    write_u32(this + 0x3D0, 0);
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_8);
    write_f32(this + 0x328, global_9);
    write_f32(this + 0x32C, global_9);
    let object_3b0_3 = read_u32(this + 0x3B0) as usize;
    let method = read_u32(object_3b0_3 + 8) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x3B0) as u32, (this + 0x394) as u32, 2, global_8, global_7);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5110` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5110() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A5120` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a5120() -> u32 {
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5130` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_8006cd40_807a5130(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 == 1 {
        call1(0x8006_CD40, this as u32);
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        let global = read_f32(platform::rel(0x807D_0500usize));
        write_f32(this + 0x3B4, field_ac);
        write_f32(this + 0x3B8, field_b0);
        write_f32(this + 0x3BC, field_b4);
        write_f32(this + 0x3C0, global);
        let object_3b0 = read_u32(this + 0x3B0) as usize;
        write_f32(stack, field_ac);
        let method_3 = read_u32(object_3b0 + 0xC) as usize;
        write_f32(stack + 4, field_b0);
        write_f32(stack + 8, field_b4);
        let method_call = platform::guest_fn!(method_3, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x3B0) as u32, field_ac, field_b0, field_b4);
        let field_3cc = read_u32(this + 0x3CC);
        if field_3cc == 0 {
            let object_3d4 = read_u32(this + 0x3D4) as usize;
            let method = read_u32(object_3d4 + 0xA0) as usize;
            call6(method, (this + 0x3D4) as u32, platform::rel(0x8081_CBC0u32), 0, (this + 0xAC) as u32, 0, 0);
            call2(0x8006_4F50, this as u32, 0);
            return 1;
        }
        if field_3cc == 1 {
            let object_3d4_2 = read_u32(this + 0x3D4) as usize;
            let method_2 = read_u32(object_3d4_2 + 0xA0) as usize;
            call6(method_2, (this + 0x3D4) as u32, platform::rel(0x8081_CBD0u32), 0, (this + 0xAC) as u32, 0, 0);
            call2(0x8006_4F50, this as u32, 0);
            return 1;
        }
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5330` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_8008c330_807a5330(this: usize, arg4: usize) -> u32 {
    write_u32(this + 0x3D0, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method_2, arg4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    write_u8(this + 0x38D, field_0 as u8);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xA4) as usize;
    call2(method, this as u32, arg4 as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807D_0504usize));
    let global_2 = read_f32(platform::rel(0x807D_0508usize));
    write_f32(this + 0xB4, global_2);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global)));
    let field_348 = u32::from(read_u8(arg4 + 0x348));
    write_u8(this + 0x348, field_348 as u8);
    if field_348 == 0 {
        let global_3 = read_f32(platform::rel(0x807D_050Cusize));
        write_f32(this + 0xE8, global_3);
    } else {
        let global_4 = read_f32(platform::rel(0x807D_0510usize));
        write_f32(this + 0xE8, global_4);
    }
    let field_10c = read_f32(arg4 + 0x10C);
    let global_5 = read_f32(platform::rel(0x807D_0514usize));
    let field_e8 = read_f32(this + 0xE8);
    write_f32(this + 0xE8, fadds(f64::from(field_e8), f64::from((f64::from(global_5) * f64::from(field_10c)) as f32)));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807A5500` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_10_807a5500(this: usize) -> u32 {
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 == 1 {
        let object_3b0 = read_u32(this + 0x3B0) as usize;
        let method = read_u32(object_3b0 + 0x10) as usize;
        call1(method, (this + 0x3B0) as u32);
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5540` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8016d4b0_807a5540(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x3D4) as u32) != 0 {
            write_u32(this + 0x3D4, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x3D4) as u32, 0x8032_9958);
            if ((this + 0x3D4) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x3D4) as u32, 0);
            }
        }
        call2(0x8006_9060, (this + 0x394) as u32, 0xFFFF_FFFF);
        call2(0x8006_42B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5640` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_800b45f0_807a5640(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_45F0, this as u32);
    let field_7f7e31e8 = read_u32(((result.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x8081_CE18u32))) as usize);
    let global = read_u32(0x8042_A44C);
    let result_2 = call4(0x8008_F1B0, (this + 0x3D4) as u32, field_7f7e31e8, 0, global);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        let global_2 = read_u32(0x8042_A040);
        let result_3 = call2(0x800E_0380, global_2, 0xFFFF_FFFF);
        let result_4 = call3(0x800C_E350, result_3, 8, 1);
        if result_4 & 0xFF != 0 {
            write_u32(this + 0x408, 1);
        }
        write_u32(this + 0x3E8, result_2);
        let field_0 = read_u32(result_2 as usize);
        write_u32(stack, 0x4330_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807D_0548usize))) << 32) | u64::from(read_u32(platform::rel(0x807D_0548usize) + 4)));
        write_u32(stack + 4, field_0);
        let global_4 = read_f32(platform::rel(0x807D_0540usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let global_5 = read_f32(platform::rel(0x807D_0544usize));
        write_u32(this + 0x400, field_0);
        write_u32(this + 0x3E8, result_2.wrapping_add(4));
        write_f32(this + 0x3F8, (f64::from((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32) / f64::from(global_5)) as f32);
        write_f32(this + 0xEC, (f64::from((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32) / f64::from(global_5)) as f32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8083_3260u32), platform::rel(0x807D_0000u32), platform::rel(0x807D_0000u32), platform::rel(0x807D_0000u32), field_0, (f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32, fsubs(local_8, global_3), global_3 as f32);
        chosen = 1;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5750` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_807a5a00_807a5750(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x807A_5A00usize), this as u32);
    let field_40c = read_u32(this + 0x40C);
    if field_40c == 0 {
        call1(platform::rel(0x807A_57F0usize), this as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A57B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a57b0() -> u32 {
    1
}

/// Calls `0x8008F310`.
///
/// # Original (untabled)
/// - Address: `0x807A57C0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8008f310_807a57c0(arg3: u32) -> u32 {
    call1(0x8008_F310, arg3.wrapping_add(0x3D4));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5B10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5b10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5BA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5ba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5BB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5bb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5C50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5c50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5C60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5c60() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807A5C70` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_807a5c70(this: usize) -> u32 {
    let field_410 = read_u32(this + 0x410);
    if field_410 != 5 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_3320u32));
    result
}

/// Writes fixed values, starting at `+0x3FC`.
///
/// # Original (untabled)
/// - Address: `0x807A5CA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3fc_807a5ca0(this: usize) {
    write_u32(this + 0x3FC, 0xB4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5CB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5cb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5D40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5d40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5D50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5d50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A5D60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a5d60() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5D70` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_8008f170_807a5d70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_F170, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A5DE0` (`d_basesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_807a5de0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_CF20usize));
    let global_2 = read_u32(platform::rel(0x8081_CF24usize));
    let global_3 = read_u32(platform::rel(0x8081_CF28usize));
    let global_4 = read_u32(platform::rel(0x8081_CF2Cusize));
    let global_5 = read_u32(platform::rel(0x8081_CF30usize));
    let global_6 = read_u32(platform::rel(0x8081_CF34usize));
    let global_7 = read_u32(platform::rel(0x8081_CF38usize));
    let global_8 = read_u32(platform::rel(0x8081_CF3Cusize));
    let global_9 = read_u32(platform::rel(0x8081_CF40usize));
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
    method_call(platform::rel(0x8083_3260u32), platform::rel(0x8081_CFD4u32), platform::rel(0x8081_CF38u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8083_3260usize), platform::rel(0x8081_D090u32));
    write_u32(platform::rel(0x8083_326Cusize), local_b0);
    write_u32(platform::rel(0x8083_3270usize), local_b4);
    write_u32(platform::rel(0x8083_3274usize), local_b8);
    write_u32(platform::rel(0x8083_3278usize), local_a4);
    write_u32(platform::rel(0x8083_327Cusize), local_a8);
    write_u32(platform::rel(0x8083_3280usize), local_ac);
    write_u32(platform::rel(0x8083_3284usize), local_98);
    write_u32(platform::rel(0x8083_3288usize), local_9c);
    write_u32(platform::rel(0x8083_328Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_3260u32), platform::rel(0x807A_61E0u32), platform::rel(0x8083_3250u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x8081_CF44usize));
    let global_11 = read_u32(platform::rel(0x8081_CF48usize));
    let global_12 = read_u32(platform::rel(0x8081_CF4Cusize));
    let global_13 = read_u32(platform::rel(0x8081_CF50usize));
    let global_14 = read_u32(platform::rel(0x8081_CF54usize));
    let global_15 = read_u32(platform::rel(0x8081_CF58usize));
    let global_16 = read_u32(platform::rel(0x8081_CF5Cusize));
    let global_17 = read_u32(platform::rel(0x8081_CF60usize));
    let global_18 = read_u32(platform::rel(0x8081_CF64usize));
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
    method_call(platform::rel(0x8083_32A0u32), platform::rel(0x8081_CFFCu32), platform::rel(0x8081_CF5Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_32A0usize), platform::rel(0x8081_D090u32));
    write_u32(platform::rel(0x8083_32ACusize), local_8c);
    write_u32(platform::rel(0x8083_32B0usize), local_90);
    write_u32(platform::rel(0x8083_32B4usize), local_94);
    write_u32(platform::rel(0x8083_32B8usize), local_80);
    write_u32(platform::rel(0x8083_32BCusize), local_84);
    write_u32(platform::rel(0x8083_32C0usize), local_88);
    write_u32(platform::rel(0x8083_32C4usize), local_74);
    write_u32(platform::rel(0x8083_32C8usize), local_78);
    write_u32(platform::rel(0x8083_32CCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_32A0u32), platform::rel(0x807A_61E0u32), platform::rel(0x8083_3290u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x8081_CF68usize));
    let global_20 = read_u32(platform::rel(0x8081_CF6Cusize));
    let global_21 = read_u32(platform::rel(0x8081_CF70usize));
    let global_22 = read_u32(platform::rel(0x8081_CF74usize));
    let global_23 = read_u32(platform::rel(0x8081_CF78usize));
    let global_24 = read_u32(platform::rel(0x8081_CF7Cusize));
    let global_25 = read_u32(platform::rel(0x8081_CF80usize));
    let global_26 = read_u32(platform::rel(0x8081_CF84usize));
    let global_27 = read_u32(platform::rel(0x8081_CF88usize));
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
    method_call(platform::rel(0x8083_32E0u32), platform::rel(0x8081_D020u32), platform::rel(0x8081_CF80u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_32E0usize), platform::rel(0x8081_D090u32));
    write_u32(platform::rel(0x8083_32ECusize), local_68);
    write_u32(platform::rel(0x8083_32F0usize), local_6c);
    write_u32(platform::rel(0x8083_32F4usize), local_70);
    write_u32(platform::rel(0x8083_32F8usize), local_5c);
    write_u32(platform::rel(0x8083_32FCusize), local_60);
    write_u32(platform::rel(0x8083_3300usize), local_64);
    write_u32(platform::rel(0x8083_3304usize), local_50);
    write_u32(platform::rel(0x8083_3308usize), local_54);
    write_u32(platform::rel(0x8083_330Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_32E0u32), platform::rel(0x807A_61E0u32), platform::rel(0x8083_32D0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x8081_CF8Cusize));
    let global_29 = read_u32(platform::rel(0x8081_CF90usize));
    let global_30 = read_u32(platform::rel(0x8081_CF94usize));
    let global_31 = read_u32(platform::rel(0x8081_CF98usize));
    let global_32 = read_u32(platform::rel(0x8081_CF9Cusize));
    let global_33 = read_u32(platform::rel(0x8081_CFA0usize));
    let global_34 = read_u32(platform::rel(0x8081_CFA4usize));
    let global_35 = read_u32(platform::rel(0x8081_CFA8usize));
    let global_36 = read_u32(platform::rel(0x8081_CFACusize));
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
    method_call(platform::rel(0x8083_3320u32), platform::rel(0x8081_D048u32), platform::rel(0x8081_CFA4u32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_3320usize), platform::rel(0x8081_D090u32));
    write_u32(platform::rel(0x8083_332Cusize), local_44);
    write_u32(platform::rel(0x8083_3330usize), local_48);
    write_u32(platform::rel(0x8083_3334usize), local_4c);
    write_u32(platform::rel(0x8083_3338usize), local_38);
    write_u32(platform::rel(0x8083_333Cusize), local_3c);
    write_u32(platform::rel(0x8083_3340usize), local_40);
    write_u32(platform::rel(0x8083_3344usize), local_2c);
    write_u32(platform::rel(0x8083_3348usize), local_30);
    write_u32(platform::rel(0x8083_334Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_3320u32), platform::rel(0x807A_61E0u32), platform::rel(0x8083_3310u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x8081_CFB0usize));
    let global_38 = read_u32(platform::rel(0x8081_CFB4usize));
    let global_39 = read_u32(platform::rel(0x8081_CFB8usize));
    let global_40 = read_u32(platform::rel(0x8081_CFBCusize));
    let global_41 = read_u32(platform::rel(0x8081_CFC0usize));
    let global_42 = read_u32(platform::rel(0x8081_CFC4usize));
    let global_43 = read_u32(platform::rel(0x8081_CFC8usize));
    let global_44 = read_u32(platform::rel(0x8081_CFCCusize));
    let global_45 = read_u32(platform::rel(0x8081_CFD0usize));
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
    method_call(platform::rel(0x8083_3360u32), platform::rel(0x8081_D070u32), platform::rel(0x8081_CFC8u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_3360usize), platform::rel(0x8081_D090u32));
    write_u32(platform::rel(0x8083_336Cusize), local_20);
    write_u32(platform::rel(0x8083_3370usize), local_24);
    write_u32(platform::rel(0x8083_3374usize), local_28);
    write_u32(platform::rel(0x8083_3378usize), local_14);
    write_u32(platform::rel(0x8083_337Cusize), local_18);
    write_u32(platform::rel(0x8083_3380usize), local_1c);
    write_u32(platform::rel(0x8083_3384usize), global_37);
    write_u32(platform::rel(0x8083_3388usize), local_c);
    write_u32(platform::rel(0x8083_338Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8083_3360u32), platform::rel(0x807A_61E0u32), platform::rel(0x8083_3350u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A6240` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807a6240(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807A62D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807a62d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A64A0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_807a64a0(arg3: u32, arg4: u32) {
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
/// - Address: `0x807A6570` (`d_basesNP`), 208 bytes.
pub unsafe fn create_807a6570() -> u32 {
    let result = call1(0x8016_28C0, 0x5E0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_7A70);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_7A70);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3B4), 0x8016_9CD0, 0x8016_9D20, 0x40, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x434), platform::rel(0x806C_9590u32), 0x8016_6A70, 0x2C, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x48C), platform::rel(0x806F_3010u32), 0x8016_76A0, 0x2C, 2);
        call1(0x8007_F7A0, result.wrapping_add(0x4E4));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_D1B4u32));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A66B0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8007f810_807a66b0(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A6940` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_807a6b20_807a6940(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807D_0598usize))) << 32) | u64::from(read_u32(platform::rel(0x807D_0598usize) + 4)));
    write_u32(this + 0x70, 0);
    let field_74 = read_u32(this + 0x74);
    let global_2 = read_u32(0x8042_AF08);
    write_u32(stack, 0x4330_0000);
    let field_a4 = u32::from(read_u16(this + 0xA4));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807D_0588usize));
    let field_7fcafb20 = u32::from(read_u16(global_2.wrapping_mul(0xC).wrapping_sub(0x7FCA_FB20) as usize));
    let field_7fcafb1e = u32::from(read_u16(global_2.wrapping_mul(0xC).wrapping_sub(0x7FCA_FB1E) as usize));
    write_u32(stack + 4, field_7fcafb1e);
    write_u32(stack + 0xC, field_7fcafb20);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_4 = read_f32(platform::rel(0x807D_058Cusize));
    write_u16(this + 0xA4, (field_a4 | 1) as u16);
    write_f32(this + 0x7C, fsubs(local_8, global));
    write_f32(this + 0x78, fsubs(local_10, global));
    write_f32(this + 0x88, global_3);
    write_f32(this + 0x8C, global_4);
    let chosen: u32;
    if field_74 != 1 {
        write_u16(this + 0xA4, ((field_a4 | 1) | 1) as u16);
        write_u32(this + 0x74, 1);
        chosen = (field_a4 | 1) | 1;
    } else {
        chosen = field_a4;
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x350, field_4);
    let global_5 = read_f32(platform::rel(0x807D_0590usize));
    let method_call = platform::guest_fn!(platform::rel(0x807A_6B20usize), fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, chosen, field_7fcafb20, 0x4330_0000, field_7fcafb1e, platform::rel(0x807D_0580u32), global_2.wrapping_mul(0xC), global_5, fsubs(local_10, global), global as f32, fsubs(local_8, global));
    let field_350 = read_u32(this + 0x350);
    call2(0x8010_1940, field_350, this as u32);
    call1(platform::rel(0x807A_6BE0usize), this as u32);
    call1(platform::rel(0x807A_6E90usize), this as u32);
    1
}

/// Calls `0x80101940`.
///
/// # Original (untabled)
/// - Address: `0x807A6A40` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80101940_807a6a40(this: usize) -> u32 {
    let field_350 = read_u32(this + 0x350);
    call2(0x8010_1940, field_350, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A6A70` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_807a6b20_807a6a70(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x807D_0590usize));
    let method_call = platform::guest_fn!(platform::rel(0x807A_6B20usize), fn(u32, f32) -> u32);
    method_call(arg3, global);
    call1(platform::rel(0x807A_6BE0usize), arg3);
    call1(platform::rel(0x807A_6E90usize), arg3);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A6AC0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80164b20_807a6ac0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_350 = read_u32(this + 0x350);
    let result = call1(0x8016_4B20, field_350);
    write_u32(stack, result);
    let result_2 = call1(0x8024_D5D0, result);
    let field_18 = u32::from(read_u8(result_2.wrapping_add(0x18) as usize));
    if field_18 != 0 {
        let result_3 = call1(0x801B_DEE0, result_2);
        call2(0x8025_3E20, stack as u32, result_3);
    }
    call1(platform::rel(0x807A_6E90usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A6FB0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_807a6780_807a6fb0() -> u32 {
    call1(platform::rel(0x807A_6780usize), platform::rel(0x8083_339Cu32));
    let result_2 = call3(platform::rel(0x8060_0160usize), platform::rel(0x8083_339Cu32), platform::rel(0x807A_6790u32), platform::rel(0x8083_3390u32));
    result_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807A7000` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807a7000() -> u32 {
    let result = call1(0x8016_28C0, 0x1D4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_7030usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A7080` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80069060_807a7080(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(0x8042_A1AC, 0);
        call2(0x8006_9060, arg3.wrapping_add(0x138), 0xFFFF_FFFF);
        call2(0x800F_2770, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A7100` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_8016a960_807a7100(arg3: u32) -> u32 {
    let global = read_u32(0x8042_AE10);
    call6(0x8016_A960, arg3.wrapping_add(0x138), 0x1000, global, platform::rel(0x8081_D338u32), 0x20, 0);
    call1(platform::rel(0x807A_71C0usize), arg3);
    call1(0x8016_A9B0, arg3.wrapping_add(0x138));
    call1(platform::rel(0x807A_7220usize), arg3);
    call1(platform::rel(0x807A_7550usize), arg3);
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A71D0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_0_807a71d0(this: usize) -> u32 {
    let field_154 = read_u32(this + 0x154);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_154.wrapping_mul(0xC).wrapping_add(platform::rel(0x807D_0604u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807D_0604u32));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A7210` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a7210() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A7560` (`d_basesNP`), 756 bytes.
pub unsafe fn step_through_80101670_807a7560(this: usize) -> u32 {
    let field_168 = read_u32(this + 0x168);
    let chosen: u32;
    let chosen_2: u32;
    if (field_168 as i32) >= 0 {
        let field_16c = read_u32(this + 0x16C);
        let chosen_3: u32;
        let chosen_4: u32;
        if (field_16c as i32) > 0 {
            chosen_3 = field_16c;
            chosen_4 = 0;
        } else {
            chosen_3 = 0;
            chosen_4 = 0xFFFF_FFFF;
        }
        chosen = chosen_3;
        chosen_2 = chosen_4;
    } else {
        chosen = 0;
        chosen_2 = 0xFFFF_FFFF;
    }
    let field_178 = read_u32(this + 0x178);
    let chosen_5: u32;
    let chosen_6: u32;
    if (field_178 as i32) >= 0 {
        let field_17c = read_u32(this + 0x17C);
        let chosen_7: u32;
        let chosen_8: u32;
        if (field_17c as i32) > (chosen as i32) {
            chosen_7 = field_17c;
            chosen_8 = 1;
        } else {
            chosen_7 = chosen;
            chosen_8 = chosen_2;
        }
        chosen_5 = chosen_7;
        chosen_6 = chosen_8;
    } else {
        chosen_5 = chosen;
        chosen_6 = chosen_2;
    }
    let field_188 = read_u32(this + 0x188);
    let chosen_9: u32;
    let chosen_10: u32;
    if (field_188 as i32) >= 0 {
        let field_18c = read_u32(this + 0x18C);
        let chosen_11: u32;
        let chosen_12: u32;
        if (field_18c as i32) > (chosen_5 as i32) {
            chosen_11 = field_18c;
            chosen_12 = 2;
        } else {
            chosen_11 = chosen_5;
            chosen_12 = chosen_6;
        }
        chosen_9 = chosen_11;
        chosen_10 = chosen_12;
    } else {
        chosen_9 = chosen_5;
        chosen_10 = chosen_6;
    }
    let field_198 = read_u32(this + 0x198);
    let chosen_13: u32;
    if (field_198 as i32) >= 0 {
        let field_19c = read_u32(this + 0x19C);
        let chosen_14: u32;
        if (field_19c as i32) > (chosen_9 as i32) {
            chosen_14 = 3;
        } else {
            chosen_14 = chosen_10;
        }
        chosen_13 = chosen_14;
    } else {
        chosen_13 = chosen_10;
    }
    let chosen_15: u32;
    if (chosen_13 as i32) >= 0 {
        let field_168_2 = read_u32((((this as u32).wrapping_add(chosen_13 << 4)).wrapping_add(0x168)) as usize);
        write_u32(this + 0x1A8, field_168_2);
        let field_170 = read_u32((((this as u32).wrapping_add(chosen_13 << 4)).wrapping_add(0x170)) as usize);
        write_u32(this + 0x1AC, field_170);
        let field_174 = read_u32((((this as u32).wrapping_add(chosen_13 << 4)).wrapping_add(0x174)) as usize);
        write_u32(this + 0x1B0, field_174);
        call3(0x8010_1670, ((this as u32).wrapping_add(chosen_13 << 4)).wrapping_add(0x168), (this as u32).wrapping_add(chosen_13 << 4), ((this as u32).wrapping_add(chosen_13 << 4)).wrapping_add(0x168));
        let result_2 = call1(platform::rel(0x807A_7860usize), this as u32);
        chosen_15 = result_2;
    } else {
        write_u32(this + 0x1A8, 0xFFFF_FFFF);
        write_u32(this + 0x1AC, 0);
        write_u32(this + 0x1B0, 0);
        let pointer = read_u32(0x8042_A1A0) as usize;
        let result_3 = call3(0x8010_0900, this as u32, 0x8043_0000, chosen_13);
        let chosen_16: u32;
        if result_3 != 0 {
            let result_4 = call1(platform::rel(0x807A_78C0usize), this as u32);
            chosen_16 = result_4;
        } else {
            let global = read_u32(0x8042_A464);
            let global_2 = read_u32(0x8042_9F50);
            let object_4 = read_u32(((global_2.wrapping_add(global << 2)).wrapping_add(4)) as usize) as usize;
            let field_1c = read_u32(object_4 + 0x1C);
            let chosen_17: u32;
            if field_1c & 2 != 0 {
                let field_259 = u32::from(read_u8(pointer + 0x259));
                write_u8(pointer + 0x259, (field_259 | 1) as u8);
                chosen_17 = 1;
            } else {
                chosen_17 = 0;
            }
            let global_3 = read_u32(0x8042_A464);
            let object_4_2 = read_u32(((global_2.wrapping_add(global_3 << 2)).wrapping_add(4)) as usize) as usize;
            let field_1c_2 = read_u32(object_4_2 + 0x1C);
            let chosen_18: u32;
            if field_1c_2 & 1 != 0 {
                let field_259_2 = u32::from(read_u8(pointer + 0x259));
                write_u8(pointer + 0x259, (field_259_2 | 2) as u8);
                chosen_18 = 1;
            } else {
                chosen_18 = chosen_17;
            }
            let global_4 = read_u32(0x8042_A464);
            let object_4_3 = read_u32(((global_2.wrapping_add(global_4 << 2)).wrapping_add(4)) as usize) as usize;
            let field_1c_3 = read_u32(object_4_3 + 0x1C);
            let chosen_19: u32;
            if field_1c_3 & 8 != 0 {
                let field_259_3 = u32::from(read_u8(pointer + 0x259));
                write_u8(pointer + 0x259, (field_259_3 | 4) as u8);
                chosen_19 = 1;
            } else {
                chosen_19 = chosen_18;
            }
            let global_5 = read_u32(0x8042_A464);
            let object_4_4 = read_u32(((global_2.wrapping_add(global_5 << 2)).wrapping_add(4)) as usize) as usize;
            let field_1c_4 = read_u32(object_4_4 + 0x1C);
            let chosen_20: u32;
            if field_1c_4 & 4 != 0 {
                let field_259_4 = u32::from(read_u8(pointer + 0x259));
                write_u8(pointer + 0x259, (field_259_4 | 8) as u8);
                chosen_20 = 1;
            } else {
                chosen_20 = chosen_19;
            }
            let global_6 = read_u32(0x8042_A464);
            let object_4_5 = read_u32(((global_2.wrapping_add(global_6 << 2)).wrapping_add(4)) as usize) as usize;
            let field_1c_5 = read_u32(object_4_5 + 0x1C);
            let chosen_21: u32;
            if field_1c_5 & 0x100 != 0 {
                let field_259_5 = u32::from(read_u8(pointer + 0x259));
                write_u8(pointer + 0x259, (field_259_5 | 0x10) as u8);
                chosen_21 = 1;
            } else {
                chosen_21 = chosen_20;
            }
            let global_7 = read_u32(0x8042_A464);
            let object_4_6 = read_u32(((global_2.wrapping_add(global_7 << 2)).wrapping_add(4)) as usize) as usize;
            let field_14 = read_u32(object_4_6 + 0x14);
            let chosen_22: u32;
            if field_14 & 2 != 0 {
                let field_258 = u32::from(read_u8(pointer + 0x258));
                write_u8(pointer + 0x258, (field_258 | 1) as u8);
                chosen_22 = 1;
            } else {
                chosen_22 = chosen_21;
            }
            let global_8 = read_u32(0x8042_A464);
            let object_4_7 = read_u32(((global_2.wrapping_add(global_8 << 2)).wrapping_add(4)) as usize) as usize;
            let field_14_2 = read_u32(object_4_7 + 0x14);
            let chosen_23: u32;
            if field_14_2 & 1 != 0 {
                let field_258_2 = u32::from(read_u8(pointer + 0x258));
                write_u8(pointer + 0x258, (field_258_2 | 2) as u8);
                chosen_23 = 1;
            } else {
                chosen_23 = chosen_22;
            }
            let global_9 = read_u32(0x8042_A464);
            let object_4_8 = read_u32(((global_2.wrapping_add(global_9 << 2)).wrapping_add(4)) as usize) as usize;
            let field_14_3 = read_u32(object_4_8 + 0x14);
            let chosen_24: u32;
            if field_14_3 & 8 != 0 {
                let field_258_3 = u32::from(read_u8(pointer + 0x258));
                write_u8(pointer + 0x258, (field_258_3 | 4) as u8);
                chosen_24 = 1;
            } else {
                chosen_24 = chosen_23;
            }
            let global_10 = read_u32(0x8042_A464);
            let object_4_9 = read_u32(((global_2.wrapping_add(global_10 << 2)).wrapping_add(4)) as usize) as usize;
            let field_14_4 = read_u32(object_4_9 + 0x14);
            let chosen_25: u32;
            if field_14_4 & 4 != 0 {
                let field_258_4 = u32::from(read_u8(pointer + 0x258));
                write_u8(pointer + 0x258, (field_258_4 | 8) as u8);
                chosen_25 = 1;
            } else {
                chosen_25 = chosen_24;
            }
            let chosen_26: u32;
            if chosen_25 != 0 {
                let result_5 = call3(platform::rel(0x807A_78C0usize), this as u32, object_4_9 as u32, global);
                chosen_26 = result_5;
            } else {
                chosen_26 = chosen_25;
            }
            chosen_16 = chosen_26;
        }
        chosen_15 = chosen_16;
    }
    chosen_15
}

/// Calls `0x807A7A10`.
///
/// # Original (untabled)
/// - Address: `0x807A7A80` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807a7a10_807a7a80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x807A_7A10usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A7A90` (`d_basesNP`), 420 bytes.
pub unsafe fn step_through_807a7550_807a7a90(this: usize) -> u32 {
    let field_1bc = read_u32(this + 0x1BC);
    let global = read_u32(0x8042_9F50);
    let pointer = read_u32(0x8042_A284) as usize;
    let chosen: u32;
    if field_1bc != 0 {
        if field_1bc == 1 {
            let field_5f4 = read_u32(pointer + 0x5F4);
            if field_5f4 == 0 {
                write_u32(this + 0x1BC, 0);
                let result = call4(platform::rel(0x807A_7550usize), this as u32, 0x8043_0000, global, pointer as u32);
                return result;
            }
            return this as u32;
        }
        if field_1bc == 2 {
            let field_5f4_2 = read_u32(pointer + 0x5F4);
            if field_5f4_2 == 0 {
                write_u32(this + 0x1BC, 0);
                return this as u32;
            }
            return this as u32;
        }
        if field_1bc == 3 {
            let field_5f4_3 = read_u32(pointer + 0x5F4);
            if field_5f4_3 == 0 {
                write_u32(pointer + 0x604, 8);
                write_u32(pointer + 0x5F4, (this + 0x1C0) as u32);
                write_u32(pointer + 0x5F0, 0);
                write_u8(pointer + 0x624, 0);
                write_u32(pointer + 0x608, 0);
                write_u32(this + 0x1BC, 1);
            }
            return this as u32;
        }
        chosen = this as u32;
    } else {
        let global_2 = read_u32(0x8042_A464);
        let object_4 = read_u32(((global.wrapping_add(global_2 << 2)).wrapping_add(4)) as usize) as usize;
        let field_1c = read_u32(object_4 + 0x1C);
        let chosen_2: u32;
        if field_1c & 0x800 != 0 {
            let field_1b4 = read_u32(this + 0x1B4);
            let field_1b8 = read_u32(this + 0x1B8);
            if field_1b4 == field_1b8 {
                write_u32(pointer + 0x604, 8);
                write_u32(pointer + 0x5F4, (this + 0x1C0) as u32);
                write_u32(pointer + 0x5F0, 0);
                write_u8(pointer + 0x624, 0);
                write_u32(pointer + 0x608, 0);
                write_u32(this + 0x1BC, 1);
                return this as u32;
            }
            write_u32(this + 0x1B8, field_1b4);
            let result_2 = call4(platform::rel(0x807A_7C40usize), this as u32, field_1b4, global, pointer as u32);
            write_u32(this + 0x1BC, 3);
            chosen_2 = result_2;
        } else {
            let field_1b8_2 = read_u32(this + 0x1B8);
            let chosen_3: u32;
            if field_1b8_2 == 0 {
                if field_1c & 2 == 0 {
                    if field_1c & 4 == 0 {
                        return this as u32;
                    }
                }
                write_u32(this + 0x1BC, 2);
                write_u32(this + 0x1B8, 1);
                let result_3 = call4(platform::rel(0x807A_7C40usize), this as u32, 2, global, pointer as u32);
                chosen_3 = result_3;
            } else {
                if field_1b8_2 == 1 {
                    if field_1c & 1 == 0 {
                        if field_1c & 8 == 0 {
                            return this as u32;
                        }
                    }
                    write_u32(this + 0x1BC, 2);
                    write_u32(this + 0x1B8, 0);
                    let result_4 = call4(platform::rel(0x807A_7C40usize), this as u32, 2, global, pointer as u32);
                    return result_4;
                }
                chosen_3 = this as u32;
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
/// - Address: `0x807A7D30` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_807a7f10_807a7d30(arg3: u32) -> u32 {
    call1(platform::rel(0x807A_7F10usize), arg3);
    let result_2 = call1(platform::rel(0x807A_7EB0usize), arg3);
    result_2
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807A8010` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807a8010() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_0664usize));
    let global_2 = read_f32(platform::rel(0x807D_0668usize));
    let global_3 = read_f32(platform::rel(0x807D_066Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_D30Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_D318usize), global);
    write_f32(platform::rel(0x8081_D31Cusize), global_2);
    write_f32(platform::rel(0x8081_D320usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x807A_80A0u32), platform::rel(0x8083_33B0u32), platform::rel(0x8081_D300u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_33BCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807A80A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807a80a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_D300u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A8240` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_807a8440_807a8240(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807D_0688usize))) << 32) | u64::from(read_u32(platform::rel(0x807D_0688usize) + 4)));
    write_u32(this + 0x70, 0);
    let field_74 = read_u32(this + 0x74);
    let global_2 = read_u32(0x8042_AF08);
    write_u32(stack, 0x4330_0000);
    let field_a4 = u32::from(read_u16(this + 0xA4));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807D_0678usize));
    let field_7fcafb20 = u32::from(read_u16(global_2.wrapping_mul(0xC).wrapping_sub(0x7FCA_FB20) as usize));
    let field_7fcafb1e = u32::from(read_u16(global_2.wrapping_mul(0xC).wrapping_sub(0x7FCA_FB1E) as usize));
    write_u32(stack + 4, field_7fcafb1e);
    write_u32(stack + 0xC, field_7fcafb20);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_4 = read_f32(platform::rel(0x807D_067Cusize));
    write_u16(this + 0xA4, (field_a4 | 1) as u16);
    write_f32(this + 0x7C, fsubs(local_8, global));
    write_f32(this + 0x78, fsubs(local_10, global));
    write_f32(this + 0x88, global_3);
    write_f32(this + 0x8C, global_4);
    let chosen: u32;
    if field_74 != 1 {
        write_u16(this + 0xA4, ((field_a4 | 1) | 1) as u16);
        write_u32(this + 0x74, 1);
        chosen = (field_a4 | 1) | 1;
    } else {
        chosen = field_a4;
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x268, field_4);
    let global_5 = read_f32(platform::rel(0x807D_0680usize));
    let method_call = platform::guest_fn!(platform::rel(0x807A_8440usize), fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, chosen, field_7fcafb20, 0x4330_0000, field_7fcafb1e, platform::rel(0x807D_0670u32), global_2.wrapping_mul(0xC), global_5, fsubs(local_10, global), global as f32, fsubs(local_8, global));
    let field_268 = read_u32(this + 0x268);
    call2(0x8010_1940, field_268, this as u32);
    call1(platform::rel(0x807A_84B0usize), this as u32);
    call1(platform::rel(0x807A_8920usize), this as u32);
    1
}

/// Calls `0x80101940`.
///
/// # Original (untabled)
/// - Address: `0x807A8340` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80101940_807a8340(this: usize) -> u32 {
    let field_268 = read_u32(this + 0x268);
    call2(0x8010_1940, field_268, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A8370` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_807a8440_807a8370(arg3: u32) -> u32 {
    let pointer = read_u32(0x8042_A1B8) as usize;
    let field_19c = u32::from(read_u8(pointer + 0x19C));
    if field_19c == 0 {
        let global = read_f32(platform::rel(0x807D_0680usize));
        let method_call = platform::guest_fn!(platform::rel(0x807A_8440usize), fn(u32, f32) -> u32);
        method_call(arg3, global);
        call1(platform::rel(0x807A_84B0usize), arg3);
        call1(platform::rel(0x807A_8920usize), arg3);
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A83E0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80164b20_807a83e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_268 = read_u32(this + 0x268);
    let result = call1(0x8016_4B20, field_268);
    write_u32(stack, result);
    let result_2 = call1(0x8024_D5D0, result);
    let field_18 = u32::from(read_u8(result_2.wrapping_add(0x18) as usize));
    if field_18 != 0 {
        let result_3 = call1(0x801B_DEE0, result_2);
        call2(0x8025_3E20, stack as u32, result_3);
    }
    call1(platform::rel(0x807A_8920usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A8A10` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_807a80c0_807a8a10() -> u32 {
    call1(platform::rel(0x807A_80C0usize), platform::rel(0x8083_33CCu32));
    let result_2 = call3(platform::rel(0x8060_0160usize), platform::rel(0x8083_33CCu32), platform::rel(0x807A_80D0u32), platform::rel(0x8083_33C0u32));
    result_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807A8A60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807a8a60() -> u32 {
    let result = call1(0x8016_28C0, 0x270);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_8A90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A8C90` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807a8c90(arg3: u32, arg4: u32) {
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

/// Calls `0x807A8DB0`.
///
/// # Original (untabled)
/// - Address: `0x807A8D20` (`d_basesNP`), 132 bytes.
pub unsafe fn call_807a8db0_807a8d20(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    let chosen: u32;
    if field_268 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x807A_8DB0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x7C, 0x8C);
            write_u8(this + 0x268, 1);
            write_u8(this + 0x269, 0);
            write_u8(this + 0x26B, 0);
            write_u8(this + 0x26D, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A8E90` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8006c5c0_807a8e90(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        let chosen_2: u32;
        if result_2 != 0 {
            chosen_2 = 0;
        } else {
            let global = read_u32(0x8031_5B98);
            let chosen_3: u32;
            if global == 0 {
                let global_2 = u32::from(read_u8(0x8042_9FE1));
                let chosen_4: u32;
                if global_2 != 0 {
                    let global_3 = u32::from(read_u8(0x8042_9FE0));
                    let chosen_5: u32;
                    if global_3 != 0 {
                        chosen_5 = 1;
                    } else {
                        chosen_5 = 0;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = 0;
                }
                if chosen_4 == 0 {
                    return 1;
                }
                chosen_3 = 0;
            } else {
                chosen_3 = 1;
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
/// - Address: `0x807A8F30` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_800c9560_807a8f30(this: usize) -> u32 {
    let field_269 = u32::from(read_u8(this + 0x269));
    if field_269 != 0 {
        let object_208 = read_u32(this + 0x208) as usize;
        let method_2 = read_u32(object_208 + 0x10) as usize;
        call1(method_2, (this + 0x208) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method = read_u32(object_78 + 0x10) as usize;
        call1(method, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807A8FA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807a8fa0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x807A8FB0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_807a8fb0(this: usize) -> u32 {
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
/// - Address: `0x807A8FF0` (`d_basesNP`), 48 bytes.
pub unsafe fn forward_to_800c9930_807a8ff0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x807A9000` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800b44d0_807a9000(this: usize) -> u32 {
    let field_26a = u32::from(read_u8(this + 0x26A));
    let field_260 = read_u32((((this as u32).wrapping_add(field_26a.leading_zeros().rotate_left(29) & 0x1FFF_FFFC)).wrapping_add(0x260)) as usize);
    let result = call3(0x800B_44D0, field_260, 0, 0);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807A9140` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807a9140(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A9210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a9210() {
}

/// Calls `0x8019CA00`.
///
/// # Original (untabled)
/// - Address: `0x807A92B0` (`d_basesNP`), 36 bytes.
pub unsafe fn call_8019ca00_807a92b0() -> u32 {
    let global = read_u32(0x8042_A204);
    if global != 0 {
        return 0x8043_0000;
    }
    let global_2 = read_u32(0x8042_A4A8);
    let result = call2(0x8019_CA00, global_2, 1);
    result
}

/// Calls `0x80195380`.
///
/// # Original (untabled)
/// - Address: `0x807A92E0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80195380_807a92e0(this: usize) -> u32 {
    let global = read_u32(0x8042_A204);
    if global == 0 {
        write_u8(this + 0x26D, 1);
    }
    let global_2 = read_u32(0x8042_A488);
    let result = call3(0x8019_5380, global_2, 0x7F, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A9380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a9380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A9390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a9390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A9400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a9400() {
}

/// Calls `0x807A9000`.
///
/// # Original (untabled)
/// - Address: `0x807A9410` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807a9000_807a9410(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x807A_9000usize), arg3);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x807A95B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_807a95b0() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A96C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a96c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A9830` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a9830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A99C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a99c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A99D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a99d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A99E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a99e0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807A99F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807a99f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807A9A00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807a9a00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807A9A10` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807a9a10(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807A9A70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807a9a70(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807A9A80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807a9a80(this: usize) -> u32 {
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
/// - Address: `0x807A9AA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807a9aa0(this: usize) -> u32 {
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
/// - Address: `0x807A9AC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807a9ac0(this: usize) -> u32 {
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
/// - Address: `0x807A9AE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807a9ae0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807A9AF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807a9af0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807A9B00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807a9b00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807A9B10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807a9b10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807A9B20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807a9b20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A9B30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807a9b30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AA250` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807aa250(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807AA2E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807aa2e0() -> u32 {
    let result = call1(0x8016_28C0, 0x210);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_A9A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AA3F0` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_8008f620_807aa3f0() -> u32 {
    let result = call1(0x8008_F620, 0x2BA);
    let chosen: u32;
    if result != 1 {
        chosen = 0;
    } else {
        let result_2 = call1(0x8008_F620, 0x2BC);
        let chosen_2: u32;
        if result_2 != 1 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x8008_F620, 0x2B6);
            let chosen_3: u32;
            if result_3 != 1 {
                chosen_3 = 0;
            } else {
                let result_4 = call1(0x8008_F620, 0x2B9);
                let chosen_4: u32;
                if result_4 != 1 {
                    chosen_4 = 0;
                } else {
                    let result_5 = call1(0x8008_F620, 0x2D1);
                    let chosen_5: u32;
                    if result_5 != 1 {
                        chosen_5 = 0;
                    } else {
                        let result_6 = call1(0x8008_F620, 0x2D4);
                        let chosen_6: u32;
                        if result_6 != 1 {
                            chosen_6 = 0;
                        } else {
                            let result_7 = call1(0x8008_F620, 0x2D5);
                            let chosen_7: u32;
                            if result_7 != 1 {
                                chosen_7 = 0;
                            } else {
                                let result_8 = call1(0x8008_F620, 0x2CE);
                                let chosen_8: u32;
                                if result_8 != 1 {
                                    chosen_8 = 0;
                                } else {
                                    let result_9 = call1(0x8008_F620, 0x2DF);
                                    let chosen_9: u32;
                                    if result_9 != 1 {
                                        chosen_9 = 0;
                                    } else {
                                        let result_10 = call1(0x8008_F620, 0x2E0);
                                        let chosen_10: u32;
                                        if result_10 != 1 {
                                            chosen_10 = 0;
                                        } else {
                                            let result_11 = call1(0x8008_F620, 0x2E1);
                                            let chosen_11: u32;
                                            if result_11 != 1 {
                                                chosen_11 = 0;
                                            } else {
                                                let result_12 = call1(0x8008_F620, 0x2E2);
                                                chosen_11 = result_12.wrapping_sub(1).leading_zeros() >> 5;
                                            }
                                            chosen_10 = chosen_11;
                                        }
                                        chosen_9 = chosen_10;
                                    }
                                    chosen_8 = chosen_9;
                                }
                                chosen_7 = chosen_8;
                            }
                            chosen_6 = chosen_7;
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

/// Calls `0x8006A6F0`.
///
/// # Original (untabled)
/// - Address: `0x807AA530` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8006a6f0_807aa530(arg3: u32) -> u32 {
    call1(0x8006_A6F0, arg3);
    1
}

/// Calls `0x800DF840`.
///
/// # Original (untabled)
/// - Address: `0x807AA560` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800df840_807aa560() -> u32 {
    let global = read_u32(0x8042_A038);
    let global_2 = read_u32(platform::rel(0x8081_DA8Cusize));
    call4(0x800D_F840, global, platform::rel(0x8081_DA90u32), global_2, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AA5B0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800df4e0_807aa5b0() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    if result == 0 {
        let result_2 = call1(0x8006_A760, result);
        if result_2 != 0 {
            return 1;
        }
    }
    0
}

/// Writes fixed values, starting at `+0xF8`.
///
/// # Original (untabled)
/// - Address: `0x807AA780` (`d_basesNP`), 168 bytes.
pub unsafe fn reset_f8_807aa780(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    let object_d0 = read_u32(this + 0xD0) as usize;
    let field_67c = u32::from(read_u8(object_b8 + 0x67C));
    let object_d4 = read_u32(this + 0xD4) as usize;
    let object_d8 = read_u32(this + 0xD8) as usize;
    let object_dc = read_u32(this + 0xDC) as usize;
    let object_e0 = read_u32(this + 0xE0) as usize;
    let object_e4 = read_u32(this + 0xE4) as usize;
    let object_e8 = read_u32(this + 0xE8) as usize;
    let object_ec = read_u32(this + 0xEC) as usize;
    if field_67c != 0 {
        let field_268 = u32::from(read_u8(object_d0 + 0x268));
        if field_268 != 0 {
            let field_278 = u32::from(read_u8(object_d4 + 0x278));
            if field_278 != 0 {
                let field_27c = u32::from(read_u8(object_d8 + 0x27C));
                if field_27c != 0 {
                    let field_e48 = u32::from(read_u8(object_dc + 0xE48));
                    if field_e48 != 0 {
                        let field_e48_2 = u32::from(read_u8(object_e0 + 0xE48));
                        if field_e48_2 != 0 {
                            let field_e48_3 = u32::from(read_u8(object_e4 + 0xE48));
                            if field_e48_3 != 0 {
                                let field_2d8 = u32::from(read_u8(object_e8 + 0x2D8));
                                if field_2d8 != 0 {
                                    let field_220 = u32::from(read_u8(object_ec + 0x220));
                                    if field_220 != 0 {
                                        write_u32(this + 0xF8, 0);
                                        return 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    0
}

/// Calls `0x8006CBA0`.
///
/// # Original (untabled)
/// - Address: `0x807AA830` (`d_basesNP`), 156 bytes.
pub unsafe fn call_8006cba0_807aa830(this: usize) -> u32 {
    let field_f8 = read_u32(this + 0xF8);
    let result = call5(0x8006_CBA0, 0x2BA, this as u32, field_f8, 0, 0);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        write_u32((((this as u32).wrapping_add(field_f8 << 2)).wrapping_add(0xC0)) as usize, result);
        let field_b8 = read_u32(this + 0xB8);
        write_u32(((field_b8.wrapping_add(field_f8 << 2)).wrapping_add(0x64C)) as usize, result);
        let field_f8_2 = read_u32(this + 0xF8);
        write_u32(this + 0xF8, field_f8_2.wrapping_add(1));
        let chosen_2: u32;
        if (field_f8_2.wrapping_add(1) as i32) < (4u32 as i32) {
            chosen_2 = 0;
        } else {
            write_u32(this + 0xF8, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x80162B00`.
///
/// # Original (untabled)
/// - Address: `0x807AA8D0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80162b00_807aa8d0(this: usize) -> u32 {
    let result = call4(0x8016_2B00, 0x2CF, this as u32, 0, 0);
    write_u32(this + 0xBC, result);
    1
}

/// Calls `0x80162A20`.
///
/// # Original (untabled)
/// - Address: `0x807AA920` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80162a20_807aa920(arg3: u32) -> u32 {
    let result = call1(0x8016_2A20, arg3);
    result.leading_zeros() >> 5
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807AA950` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807aa950(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AA980` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807aa980() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807A_A310u32));
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807AAAD0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807aaad0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AAC20` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807aac20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8083_35D0usize), 0);
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AACB0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_800b0db0_807aacb0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800B_0DB0, 0);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    let result_3 = call1(0x8016_F430, 0);
    call1(0x800B_2FB0, result_3);
    call1(platform::rel(0x807A_BEE0usize), this as u32);
    let pointer = read_u32(0x8042_A040) as usize;
    let field_26 = u32::from(read_u8(pointer + 0x26));
    write_u32(this + 0x104, field_26 as i8 as u32);
    write_u32(this + 0xF8, 0);
    call2(0x801B_E2F0, 1, field_26 as i8 as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AAD30` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_800e1be0_807aad30(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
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
/// - Address: `0x807AAD70` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_807abf50_807aad70(this: usize) -> u32 {
    call1(platform::rel(0x807A_BF50usize), this as u32);
    call1(platform::rel(0x807A_AF40usize), this as u32);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x10) as usize;
    call1(method, (this + 0x74) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807AADC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807aadc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AB000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ab000() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AB080` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807ab080(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AB090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ab090() {
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AB260` (`d_basesNP`), 44 bytes.
pub unsafe fn reset_0_807ab260() -> u32 {
    write_u32(0x8035_4E60, 0);
    write_u32(0x8035_4E64, 1);
    write_u32(0x8035_4E68, 3);
    write_u32(0x8035_4E6C, 2);
    3
}

/// Writes fixed values, starting at `+0x2DB`.
///
/// # Original (untabled)
/// - Address: `0x807AB340` (`d_basesNP`), 44 bytes.
pub unsafe fn reset_2db_807ab340(this: usize) -> u32 {
    let object_e8 = read_u32(this + 0xE8) as usize;
    write_u8(object_e8 + 0x2DB, 0);
    let object_dc = read_u32(this + 0xDC) as usize;
    write_u32(object_dc + 0xDD8, 5);
    let object_e0 = read_u32(this + 0xE0) as usize;
    write_u32(object_e0 + 0xDD8, 5);
    let object_e4 = read_u32(this + 0xE4) as usize;
    write_u32(object_e4 + 0xDD8, 5);
    object_e4 as u32
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AB440` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_0_807ab440() -> u32 {
    write_u8(0x8042_873C, 1);
    0x8043_0000
}

/// Calls `0x8019BA20`.
///
/// # Original (untabled)
/// - Address: `0x807AB450` (`d_basesNP`), 36 bytes.
pub unsafe fn call_8019ba20_807ab450(this: usize) -> u32 {
    let object_d0 = read_u32(this + 0xD0) as usize;
    write_u8(object_d0 + 0x269, 1);
    let object_d0_2 = read_u32(this + 0xD0) as usize;
    write_u8(object_d0_2 + 0x26A, 1);
    let global = read_u32(0x8042_A4A8);
    let result = call4(0x8019_BA20, global, 1, 0x8043_0000, object_d0 as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AB480` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_virtual_807ab480(this: usize, _arg4: u32, arg5: u32, _arg6: u32, arg7: u32) -> u32 {
    let object_d0 = read_u32(this + 0xD0) as usize;
    let field_26b = u32::from(read_u8(object_d0 + 0x26B));
    if field_26b == 0 {
        return this as u32;
    }
    let field_270 = read_u32(object_d0 + 0x270);
    if field_270 == 1 {
        let pointer = read_u32(0x8042_9F7C) as usize;
        write_u32(pointer + 0x384, 3);
        write_u32(pointer + 0x388, 0);
        write_u32(pointer + 0x38C, 0);
        write_u32(pointer + 0x390, 0);
        let object_d0_2 = read_u32(this + 0xD0) as usize;
        let field_26c = read_u32(object_d0_2 + 0x26C);
        if field_26c != 0 {
            let object_b8 = read_u32(this + 0xB8) as usize;
            write_u8(object_b8 + 0x67E, 1);
            let object_d0_3 = read_u32(this + 0xD0) as usize;
            let object_b8_2 = read_u32(this + 0xB8) as usize;
            let field_26c_2 = read_u32(object_d0_3 + 0x26C);
            write_u32(object_b8_2 + 0x6C4, field_26c_2.wrapping_add(1));
            let object_74 = read_u32(this + 0x74) as usize;
            let method = read_u32(object_74 + 0x18) as usize;
            let result = call6(method, (this + 0x74) as u32, platform::rel(0x8083_3720u32), object_b8_2 as u32, field_26c_2, arg7, 0);
            return result;
        }
        let pointer_2 = read_u32(0x8042_A028) as usize;
        let object_8 = read_u32(pointer_2 + 8) as usize;
        write_u8(object_8 + 0x54, 0);
        let object_c = read_u32(pointer_2 + 0xC) as usize;
        write_u8(object_c + 0x54, 0);
        let object_10 = read_u32(pointer_2 + 0x10) as usize;
        write_u8(object_10 + 0x54, 0);
        let pointer_3 = read_u32(0x8042_A2D8) as usize;
        write_u8(pointer_3 + 0xB8D, 1);
        let object_74_2 = read_u32(this + 0x74) as usize;
        let method_3 = read_u32(object_74_2 + 0x18) as usize;
        let result_2 = call6(method_3, (this + 0x74) as u32, platform::rel(0x8083_37A0u32), pointer_3 as u32, object_10 as u32, pointer_2 as u32, 0);
        return result_2;
    }
    if field_270 != 0xFFFF_FFFF {
        return this as u32;
    }
    write_u8(this + 0x108, 0);
    let object_74_3 = read_u32(this + 0x74) as usize;
    let method_2 = read_u32(object_74_3 + 0x18) as usize;
    let result_3 = call4(method_2, (this + 0x74) as u32, platform::rel(0x8083_3660u32), arg5, platform::rel(0x8083_35D0u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AB580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ab580() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AB690` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_virtual_807ab690(this: usize, _arg4: u32, arg5: u32) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    let field_680 = u32::from(read_u8(object_b8 + 0x680));
    if field_680 != 0 {
        let global = read_u32(0x8042_A464);
        let global_2 = read_u32(0x8042_9F50);
        let object_4 = read_u32(((global_2.wrapping_add(global << 2)).wrapping_add(4)) as usize) as usize;
        let field_1c = read_u32(object_4 + 0x1C);
        if field_1c & 0x10 == 0 {
            return this as u32;
        }
        let object_74 = read_u32(this + 0x74) as usize;
        let method_2 = read_u32(object_74 + 0x18) as usize;
        let result = call4(method_2, (this + 0x74) as u32, platform::rel(0x8083_3760u32), 0x8043_0000, platform::rel(0x8083_35D0u32));
        return result;
    }
    let field_67e = u32::from(read_u8(object_b8 + 0x67E));
    if field_67e != 0 {
        return this as u32;
    }
    let field_6c8 = read_u32(object_b8 + 0x6C8);
    if field_6c8 == 0 {
        let object_74_2 = read_u32(this + 0x74) as usize;
        let method = read_u32(object_74_2 + 0x18) as usize;
        let result_2 = call4(method, (this + 0x74) as u32, platform::rel(0x8083_37A0u32), arg5, platform::rel(0x8083_35D0u32));
        return result_2;
    }
    let object_74_3 = read_u32(this + 0x74) as usize;
    let method_3 = read_u32(object_74_3 + 0x18) as usize;
    let result_3 = call4(method_3, (this + 0x74) as u32, platform::rel(0x8083_36E0u32), arg5, platform::rel(0x8083_35D0u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AB730` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ab730() {
}

/// Writes fixed values, starting at `+0x67F`.
///
/// # Original (untabled)
/// - Address: `0x807AB740` (`d_basesNP`), 120 bytes.
pub unsafe fn reset_67f_807ab740(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x67F, 1);
    let object_74 = read_u32(object_b8 + 0x74) as usize;
    write_u8(object_74 + 0x29C, 1);
    let object_84 = read_u32(object_b8 + 0x84) as usize;
    write_u8(object_84 + 0x2A1, 1);
    let object_78 = read_u32(object_b8 + 0x78) as usize;
    write_u8(object_78 + 0x29C, 1);
    let object_88 = read_u32(object_b8 + 0x88) as usize;
    write_u8(object_88 + 0x2A1, 1);
    let object_7c = read_u32(object_b8 + 0x7C) as usize;
    write_u8(object_7c + 0x29C, 1);
    let object_8c = read_u32(object_b8 + 0x8C) as usize;
    write_u8(object_8c + 0x2A1, 1);
    let object_80 = read_u32(object_b8 + 0x80) as usize;
    write_u8(object_80 + 0x29C, 1);
    let object_90 = read_u32(object_b8 + 0x90) as usize;
    write_u8(object_90 + 0x2A1, 1);
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0 + 0x264, 1);
    let object_c4 = read_u32(this + 0xC4) as usize;
    write_u8(object_c4 + 0x264, 1);
    let object_c8 = read_u32(this + 0xC8) as usize;
    write_u8(object_c8 + 0x264, 1);
    let object_cc = read_u32(this + 0xCC) as usize;
    write_u8(object_cc + 0x264, 1);
    let object_d4 = read_u32(this + 0xD4) as usize;
    write_u8(object_d4 + 0x279, 1);
    object_d4 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AB7C0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807ab7c0(this: usize) -> u32 {
    let object_d4 = read_u32(this + 0xD4) as usize;
    let field_279 = u32::from(read_u8(object_d4 + 0x279));
    if field_279 != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8083_3720u32));
    result
}

/// Writes fixed values, starting at `+0x67F`.
///
/// # Original (untabled)
/// - Address: `0x807AB7F0` (`d_basesNP`), 112 bytes.
pub unsafe fn reset_67f_807ab7f0(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x67F, 0);
    let object_74 = read_u32(object_b8 + 0x74) as usize;
    write_u8(object_74 + 0x29C, 0);
    let object_84 = read_u32(object_b8 + 0x84) as usize;
    write_u8(object_84 + 0x2A1, 0);
    let object_78 = read_u32(object_b8 + 0x78) as usize;
    write_u8(object_78 + 0x29C, 0);
    let object_88 = read_u32(object_b8 + 0x88) as usize;
    write_u8(object_88 + 0x2A1, 0);
    let object_7c = read_u32(object_b8 + 0x7C) as usize;
    write_u8(object_7c + 0x29C, 0);
    let object_8c = read_u32(object_b8 + 0x8C) as usize;
    write_u8(object_8c + 0x2A1, 0);
    let object_80 = read_u32(object_b8 + 0x80) as usize;
    write_u8(object_80 + 0x29C, 0);
    let object_90 = read_u32(object_b8 + 0x90) as usize;
    write_u8(object_90 + 0x2A1, 0);
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0 + 0x264, 0);
    let object_c4 = read_u32(this + 0xC4) as usize;
    write_u8(object_c4 + 0x264, 0);
    let object_c8 = read_u32(this + 0xC8) as usize;
    write_u8(object_c8 + 0x264, 0);
    let object_cc = read_u32(this + 0xCC) as usize;
    write_u8(object_cc + 0x264, 0);
    object_cc as u32
}

/// Writes fixed values, starting at `+0xF0`.
///
/// # Original (untabled)
/// - Address: `0x807AB860` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_f0_807ab860(this: usize) {
    write_u32(this + 0xF0, 0);
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AB870` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_virtual_807ab870(this: usize) -> u32 {
    let field_f0 = read_u32(this + 0xF0);
    if (field_f0 as i32) < (4u32 as i32) {
        write_u32(this + 0xF0, field_f0.wrapping_add(1));
        return this as u32;
    }
    let pointer = read_u32(0x8042_A2D8) as usize;
    write_u8(pointer + 0xB8D, 0);
    let global = read_u32(0x8042_9F80);
    if global & 0x10 != 0 {
        let object_74 = read_u32(this + 0x74) as usize;
        let method_3 = read_u32(object_74 + 0x18) as usize;
        let result = call4(method_3, (this + 0x74) as u32, platform::rel(0x8083_3860u32), pointer as u32, platform::rel(0x8083_35D0u32));
        return result;
    }
    let object_e8 = read_u32(this + 0xE8) as usize;
    let field_2dd = u32::from(read_u8(object_e8 + 0x2DD));
    if field_2dd != 0 {
        let object_74_2 = read_u32(this + 0x74) as usize;
        let method = read_u32(object_74_2 + 0x18) as usize;
        let result_2 = call4(method, (this + 0x74) as u32, platform::rel(0x8083_37E0u32), pointer as u32, platform::rel(0x8083_35D0u32));
        return result_2;
    }
    let object_74_3 = read_u32(this + 0x74) as usize;
    let method_2 = read_u32(object_74_3 + 0x18) as usize;
    let result_3 = call4(method_2, (this + 0x74) as u32, platform::rel(0x8083_3820u32), pointer as u32, platform::rel(0x8083_35D0u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807ABAA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807abaa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807ABB90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807abb90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807ABBA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807abba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807ABBB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807abbb0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807ABBC0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807abbc0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807ABBD0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807abbd0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807ABBF0` (`d_basesNP`), 356 bytes.
pub unsafe fn step_through_807abf40_807abbf0(arg3: u32) -> u32 {
    call2(platform::rel(0x807A_BF40usize), arg3, 1);
    let result_2 = call1(0x8008_F610, 0x2BA);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        let result_3 = call1(0x8008_F610, 0x2BC);
        let chosen_2: u32;
        if result_3 == 0 {
            chosen_2 = 0;
        } else {
            let result_4 = call1(0x8008_F610, 0x2B6);
            let chosen_3: u32;
            if result_4 == 0 {
                chosen_3 = 0;
            } else {
                let result_5 = call1(0x8008_F610, 0x2B9);
                let chosen_4: u32;
                if result_5 == 0 {
                    chosen_4 = 0;
                } else {
                    let result_6 = call1(0x8008_F610, 0x2D1);
                    let chosen_5: u32;
                    if result_6 == 0 {
                        chosen_5 = 0;
                    } else {
                        let result_7 = call1(0x8008_F610, 0x2D4);
                        let chosen_6: u32;
                        if result_7 == 0 {
                            chosen_6 = 0;
                        } else {
                            let result_8 = call1(0x8008_F610, 0x2D5);
                            let chosen_7: u32;
                            if result_8 == 0 {
                                chosen_7 = 0;
                            } else {
                                let result_9 = call1(0x8008_F610, 0x2CE);
                                let chosen_8: u32;
                                if result_9 == 0 {
                                    chosen_8 = 0;
                                } else {
                                    let result_10 = call1(0x8008_F610, 0x2DF);
                                    let chosen_9: u32;
                                    if result_10 == 0 {
                                        chosen_9 = 0;
                                    } else {
                                        let result_11 = call1(0x8008_F610, 0x2E0);
                                        let chosen_10: u32;
                                        if result_11 == 0 {
                                            chosen_10 = 0;
                                        } else {
                                            let result_12 = call1(0x8008_F610, 0x2E1);
                                            let chosen_11: u32;
                                            if result_12 == 0 {
                                                chosen_11 = 0;
                                            } else {
                                                let result_13 = call1(0x8008_F610, 0x2E2);
                                                let chosen_12: u32;
                                                if result_13 == 0 {
                                                    chosen_12 = 0;
                                                } else {
                                                    let global = read_u32(0x8042_A038);
                                                    let global_2 = read_u32(platform::rel(0x8081_DA8Cusize));
                                                    call2(0x800D_F130, global.wrapping_add(4), global_2);
                                                    chosen_12 = 1;
                                                }
                                                chosen_11 = chosen_12;
                                            }
                                            chosen_10 = chosen_11;
                                        }
                                        chosen_9 = chosen_10;
                                    }
                                    chosen_8 = chosen_9;
                                }
                                chosen_7 = chosen_8;
                            }
                            chosen_6 = chosen_7;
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

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807AC120` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807ac120(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807AC180` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807ac180(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807AC190` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807ac190(this: usize) -> u32 {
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
/// - Address: `0x807AC1B0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807ac1b0(this: usize) -> u32 {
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
/// - Address: `0x807AC1D0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807ac1d0(this: usize) -> u32 {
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
/// - Address: `0x807AC1F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807ac1f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807AC200` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807ac200(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807AC210` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807ac210(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807AC220` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807ac220(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807AC230` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807ac230(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807AC240` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807ac240(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807AC250` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807ac250(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807ACBE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807acbe0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807ACC70` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807acc70() -> u32 {
    let result = call1(0x8016_28C0, 0x1DC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_D000usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800DF840`.
///
/// # Original (untabled)
/// - Address: `0x807ACDC0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800df840_807acdc0() -> u32 {
    let global = read_u32(0x8042_A038);
    let global_2 = read_u32(platform::rel(0x8081_E020usize));
    call4(0x800D_F840, global, platform::rel(0x8081_E028u32), global_2, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807ACE10` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800df4e0_807ace10() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    if result == 0 {
        let result_2 = call1(0x8006_A760, result);
        if result_2 != 0 {
            return 1;
        }
    }
    0
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807ACF00` (`d_basesNP`), 48 bytes.
pub unsafe fn test_state_807acf00(this: usize) -> u32 {
    let object_bc = read_u32(this + 0xBC) as usize;
    let object_c0 = read_u32(this + 0xC0) as usize;
    let field_50c = u32::from(read_u8(object_bc + 0x50C));
    if field_50c != 0 {
        let field_294 = u32::from(read_u8(object_c0 + 0x294));
        if field_294 != 0 {
            return 1;
        }
    }
    0
}

/// Calls `0x80162A20`.
///
/// # Original (untabled)
/// - Address: `0x807ACF80` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80162a20_807acf80(arg3: u32) -> u32 {
    let result = call1(0x8016_2A20, arg3);
    result.leading_zeros() >> 5
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807ACFB0` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807acfb0(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807ACFE0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807acfe0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807A_CCA0u32));
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807AD130` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807ad130(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AD280` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807ad280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8083_3890usize), 0);
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AD310` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_800b0db0_807ad310(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800B_0DB0, 0);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    call1(0x8016_F430, 0);
    call1(platform::rel(0x807A_DB90usize), arg3);
    let global = read_u32(0x8042_9F80);
    write_u32(0x8042_9F80, global & 0x7FFF_FFFF);
    call1(0x801B_E2F0, 1);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AD380` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_800e1be0_807ad380(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AD3C0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_807adc00_807ad3c0(this: usize) -> u32 {
    call1(platform::rel(0x807A_DC00usize), this as u32);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x10) as usize;
    call1(method, (this + 0x74) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807AD410` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807ad410(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AD560` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807ad560(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AD570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ad570() {
}

/// Writes fixed values, starting at `+0x50D`.
///
/// # Original (untabled)
/// - Address: `0x807AD580` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_50d_807ad580(this: usize) -> u32 {
    let object_bc = read_u32(this + 0xBC) as usize;
    write_u8(object_bc + 0x50D, 1);
    object_bc as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AD6C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ad6c0() {
}

/// Calls `0x8019CA00`.
///
/// # Original (untabled)
/// - Address: `0x807AD6D0` (`d_basesNP`), 80 bytes.
pub unsafe fn call_8019ca00_807ad6d0(this: usize) -> u32 {
    write_u32(this + 0xD0, 1);
    let global = read_u32(0x8042_9F80);
    if global & 0x20 != 0 {
        let object_c0 = read_u32(this + 0xC0) as usize;
        write_u32(object_c0 + 0x28C, 3);
    } else {
        let object_c0_2 = read_u32(this + 0xC0) as usize;
        write_u32(object_c0_2 + 0x28C, 0x19);
    }
    let object_c0_3 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0_3 + 0x295, 1);
    let global_2 = read_u32(0x8042_A4A8);
    let result = call3(0x8019_CA00, global_2, 7, object_c0_3 as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AD8A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ad8a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AD8B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ad8b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AD940` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807ad940() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807AD950` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807ad950() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AD960` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807ad960() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AD980` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_807adbf0_807ad980(arg3: u32) -> u32 {
    call2(platform::rel(0x807A_DBF0usize), arg3, 1);
    let result_2 = call1(0x8008_F610, 0x2BD);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        let result_3 = call1(0x8008_F610, 0x2E3);
        let chosen_2: u32;
        if result_3 == 0 {
            chosen_2 = 0;
        } else {
            let result_4 = call1(0x8008_F610, 0x2C0);
            let chosen_3: u32;
            if result_4 == 0 {
                chosen_3 = 0;
            } else {
                let global = read_u32(0x8042_A038);
                let global_2 = read_u32(platform::rel(0x8081_E020usize));
                call2(0x800D_F130, global.wrapping_add(4), global_2);
                chosen_3 = 1;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807ADDD0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807addd0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807ADE30` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807ade30(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807ADE40` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807ade40(this: usize) -> u32 {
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
/// - Address: `0x807ADE60` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807ade60(this: usize) -> u32 {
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
/// - Address: `0x807ADE80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807ade80(this: usize) -> u32 {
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
/// - Address: `0x807ADEA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807adea0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807ADEB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807adeb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807ADEC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807adec0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807ADED0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807aded0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807ADEE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807adee0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807ADEF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807adef0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807ADF00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807adf00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807ADF10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807adf10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AE340` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807ae340(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807AE3D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807ae3d0() -> u32 {
    let result = call1(0x8016_28C0, 0x1D8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_E720usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AE4B0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8008f620_807ae4b0() -> u32 {
    let result = call1(0x8008_F620, 0x2C8);
    let chosen: u32;
    if result != 1 {
        chosen = 0;
    } else {
        let global = read_u32(0x8042_9F80);
        let chosen_2: u32;
        if global & 0x20 != 0 {
            let result_2 = call1(0x8008_F620, 0x2CA);
            if result_2 == 1 {
                return 1;
            }
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x8008_F620, 0x2C9);
            let chosen_3: u32;
            if result_3 != 1 {
                chosen_3 = 0;
            } else {
                chosen_3 = 1;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x8006A6F0`.
///
/// # Original (untabled)
/// - Address: `0x807AE530` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8006a6f0_807ae530(arg3: u32) -> u32 {
    call1(0x8006_A6F0, arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AE560` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_80162b00_807ae560(this: usize) -> u32 {
    let result = call4(0x8016_2B00, 0x2C8, this as u32, 0, 0);
    write_u32(this + 0xB8, result);
    let result_2 = call4(0x8016_2B00, 0x2CF, this as u32, 0, 0);
    write_u32(this + 0xBC, result_2);
    let global = read_u32(0x8042_9F80);
    let chosen: u32;
    let chosen_2: u32;
    if global & 0x20 != 0 {
        let result_3 = call4(0x8016_2B00, 0x2CA, this as u32, 0, 0);
        chosen = result_3;
        chosen_2 = 0;
    } else {
        let result_4 = call4(0x8016_2B00, 0x2C9, this as u32, 0, 0);
        chosen = 0;
        chosen_2 = result_4;
    }
    write_u32(this + 0xC4, chosen);
    write_u32(this + 0xC0, chosen_2);
    write_u32(result.wrapping_add(0x244) as usize, chosen_2);
    write_u32(result.wrapping_add(0x248) as usize, chosen);
    1
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807AE640` (`d_basesNP`), 96 bytes.
pub unsafe fn test_state_807ae640(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    let object_c0 = read_u32(this + 0xC0) as usize;
    let field_91c = u32::from(read_u8(object_b8 + 0x91C));
    let object_c4 = read_u32(this + 0xC4) as usize;
    if field_91c == 0 {
        return 0;
    }
    if (object_c0 as u32) != 0 {
        let field_8ac = u32::from(read_u8(object_c0 + 0x8AC));
        if field_8ac == 0 {
            return 0;
        }
    }
    if (object_c4 as u32) != 0 {
        let field_33c = u32::from(read_u8(object_c4 + 0x33C));
        if field_33c == 0 {
            return 0;
        }
    }
    1
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807AE6D0` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807ae6d0(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AE700` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807ae700() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807A_E400u32));
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807AE860` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807ae860(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AE9B0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807ae9b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8083_3990usize), 0);
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AEA40` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800b0db0_807aea40(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800B_0DB0, 0);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    call1(0x8016_F430, 0);
    call1(platform::rel(0x807A_EE30usize), arg3);
    call1(0x801B_E2F0, 1);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AEAA0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_800e1be0_807aeaa0(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AEAE0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_807aeea0_807aeae0(this: usize) -> u32 {
    call1(platform::rel(0x807A_EEA0usize), this as u32);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x10) as usize;
    call1(method, (this + 0x74) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807AEB30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807aeb30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807AEB40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807aeb40() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AEB50` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807aeb50() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AEB70` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_807aee90_807aeb70(this: usize) -> u32 {
    call2(platform::rel(0x807A_EE90usize), this as u32, 1);
    let result_2 = call1(0x8008_F610, 0x2C8);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        let field_c0 = read_u32(this + 0xC0);
        if field_c0 != 0 {
            let result_3 = call1(0x8008_F610, 0x2C9);
            if result_3 == 0 {
                return 0;
            }
            write_u32(this + 0xC0, 0);
        }
        let field_c4 = read_u32(this + 0xC4);
        if field_c4 != 0 {
            let result_4 = call1(0x8008_F610, 0x2CA);
            if result_4 == 0 {
                return 0;
            }
            write_u32(this + 0xC4, 0);
        }
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AEC20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aec20() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AEC30` (`d_basesNP`), 36 bytes.
pub unsafe fn call_slot_18_807aec30(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x91D, 1);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call3(method, (this + 0x74) as u32, platform::rel(0x8083_39E0u32), object_b8 as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AEC60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807aec60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AEC70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aec70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AEC80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aec80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AEC90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aec90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AECA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aeca0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807AF070` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807af070(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807AF0D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807af0d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807AF0E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807af0e0(this: usize) -> u32 {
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
/// - Address: `0x807AF100` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807af100(this: usize) -> u32 {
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
/// - Address: `0x807AF120` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807af120(this: usize) -> u32 {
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
/// - Address: `0x807AF140` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807af140(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807AF150` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807af150(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807AF160` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807af160(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807AF170` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807af170(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807AF180` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807af180(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807AF190` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807af190(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807AF1A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807af1a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AF1B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807af1b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AF460` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807af460(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807AF4F0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807af4f0() -> u32 {
    let result = call1(0x8016_28C0, 0x1D8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_F9C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AF5F0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8008f620_807af5f0() -> u32 {
    let result = call1(0x8008_F620, 0x29A);
    let chosen: u32;
    if result != 1 {
        chosen = 0;
    } else {
        let result_2 = call1(0x8008_F620, 0x2B1);
        let chosen_2: u32;
        if result_2 != 1 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x8008_F620, 0x2B2);
            let chosen_3: u32;
            if result_3 != 1 {
                chosen_3 = 0;
            } else {
                let result_4 = call1(0x8008_F620, 0x2C0);
                chosen_3 = result_4.wrapping_sub(1).leading_zeros() >> 5;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x8006A6F0`.
///
/// # Original (untabled)
/// - Address: `0x807AF670` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8006a6f0_807af670(arg3: u32) -> u32 {
    call1(0x8006_A6F0, arg3);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AF6A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_80092fd0_807af6a0() -> u32 {
    let global = read_u32(0x8042_A44C);
    let result = call3(0x8009_2FD0, 1, 0, global);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global_2 = read_u32(0x8042_A44C);
        let result_2 = call3(0x8009_30A0, 1, 0, global_2);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            call3(0x8009_3440, 1, result, result_2);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AF7D0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800df4e0_807af7d0() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    if result == 0 {
        let result_2 = call1(0x8006_A760, result);
        if result_2 != 0 {
            return 1;
        }
    }
    0
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807AF900` (`d_basesNP`), 64 bytes.
pub unsafe fn test_state_807af900(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    let object_bc = read_u32(this + 0xBC) as usize;
    let field_2b2 = u32::from(read_u8(object_b8 + 0x2B2));
    let object_c0 = read_u32(this + 0xC0) as usize;
    if field_2b2 != 0 {
        let field_228 = u32::from(read_u8(object_bc + 0x228));
        if field_228 != 0 {
            let field_294 = u32::from(read_u8(object_c0 + 0x294));
            if field_294 != 0 {
                return 1;
            }
        }
    }
    0
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807AF970` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807af970(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807AF9A0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807af9a0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807A_F520u32));
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807AFAF0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807afaf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AFC40` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807afc40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8083_3A10usize), 0);
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AFCD0` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_800b0db0_807afcd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800B_0DB0, 0);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    call1(0x8016_F430, 0);
    call1(platform::rel(0x807B_0840usize), this as u32);
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xAFC, 0);
    call1(0x8010_2F10, pointer as u32);
    let global = read_u32(0x8042_A040);
    let result_6 = call2(0x800E_0380, global, 0xFFFF_FFFF);
    let result_7 = call3(0x800C_E350, result_6, 8, 1);
    if result_7 & 0xFF != 0 {
        write_u8(this + 0xD0, 1);
    } else {
        write_u8(this + 0xD0, 0);
    }
    call3(0x800C_E360, result_6, 8, 1);
    let global_2 = read_u32(0x8035_4E60);
    let field_7fcab170 = read_u32(((global_2 << 2).wrapping_sub(0x7FCA_B170)) as usize);
    if (field_7fcab170 as i32) < (5u32 as i32) {
        write_u32(((global_2 << 2).wrapping_sub(0x7FCA_B170)) as usize, 5);
    }
    let global_3 = read_u32(0x8035_4E64);
    let field_7fcab170_2 = read_u32(((global_3 << 2).wrapping_sub(0x7FCA_B170)) as usize);
    if (field_7fcab170_2 as i32) < (5u32 as i32) {
        write_u32(((global_3 << 2).wrapping_sub(0x7FCA_B170)) as usize, 5);
    }
    let global_4 = read_u32(0x8035_4E68);
    let field_7fcab170_3 = read_u32(((global_4 << 2).wrapping_sub(0x7FCA_B170)) as usize);
    if (field_7fcab170_3 as i32) < (5u32 as i32) {
        write_u32(((global_4 << 2).wrapping_sub(0x7FCA_B170)) as usize, 5);
    }
    let global_5 = read_u32(0x8035_4E6C);
    let field_7fcab170_4 = read_u32(((global_5 << 2).wrapping_sub(0x7FCA_B170)) as usize);
    if (field_7fcab170_4 as i32) < (5u32 as i32) {
        write_u32(((global_5 << 2).wrapping_sub(0x7FCA_B170)) as usize, 5);
    }
    call4(0x801B_E2F0, 1, 0x8035_4E90, global_5 << 2, 0x8035_4E60);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807AFE10` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_800e1be0_807afe10(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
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
/// - Address: `0x807AFE50` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_807b08b0_807afe50(this: usize) -> u32 {
    call1(platform::rel(0x807B_08B0usize), this as u32);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x10) as usize;
    call1(method, (this + 0x74) as u32);
    let global = read_u32(0x8042_A26C);
    call1(0x8010_31B0, global);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807AFEA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807afea0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 5 fields, starting at `+0x2B3`.
///
/// # Original (untabled)
/// - Address: `0x807AFEB0` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_2b3_807afeb0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9F7C) as usize;
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x2B3, 1);
    let object_26c = read_u32(object_b8 + 0x26C) as usize;
    write_u8(object_26c + 0x229, 1);
    let object_b8_2 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8_2 + 0x2B7, 1);
    let object_b8_3 = read_u32(this + 0xB8) as usize;
    let global = u32::from(read_u8(0x8031_5B9C));
    write_u32(object_b8_3 + 0x27C, global);
    write_u8(pointer + 0xAFC, 1);
    object_b8_3 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807AFF60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807aff60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807AFF70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807aff70() {
}

/// Writes fixed values, starting at `+0x2B8`.
///
/// # Original (untabled)
/// - Address: `0x807AFF80` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_2b8_807aff80(this: usize) -> u32 {
    let object_b8 = read_u32(this + 0xB8) as usize;
    write_u8(object_b8 + 0x2B8, 1);
    object_b8 as u32
}

/// Writes fixed values, starting at `+0xAFC`.
///
/// # Original (untabled)
/// - Address: `0x807B0030` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_afc_807b0030() -> u32 {
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xAFC, 0);
    pointer as u32
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807B0050` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_28c_807b0050(this: usize) -> u32 {
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u32(object_c0 + 0x28C, 1);
    let object_c0_2 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0_2 + 0x295, 1);
    object_c0_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B0070` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807b0070(this: usize) -> u32 {
    let object_c0 = read_u32(this + 0xC0) as usize;
    let field_297 = u32::from(read_u8(object_c0 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8083_3AE0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B00A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b00a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B00B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b00b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0200` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0210() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B0220` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_virtual_807b0220(this: usize) -> u32 {
    let object_c0 = read_u32(this + 0xC0) as usize;
    let field_295 = u32::from(read_u8(object_c0 + 0x295));
    if field_295 != 0 {
        return this as u32;
    }
    let field_284 = read_u32(object_c0 + 0x284);
    if field_284 == 1 {
        let object_74 = read_u32(this + 0x74) as usize;
        let method_2 = read_u32(object_74 + 0x18) as usize;
        let result = call2(method_2, (this + 0x74) as u32, platform::rel(0x8083_3C60u32));
        return result;
    }
    let object_74_2 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74_2 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x74) as u32, platform::rel(0x8083_3B60u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0270() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0360() {
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807B0370` (`d_basesNP`), 56 bytes.
pub unsafe fn reset_28c_807b0370(this: usize) -> u32 {
    let field_d0 = u32::from(read_u8(this + 0xD0));
    if field_d0 != 0 {
        let object_c0 = read_u32(this + 0xC0) as usize;
        write_u32(object_c0 + 0x28C, 2);
    } else {
        let object_c0_2 = read_u32(this + 0xC0) as usize;
        write_u32(object_c0_2 + 0x28C, 0x16);
    }
    let object_c0_3 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0_3 + 0x295, 1);
    object_c0_3 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0450() {
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x807B0460` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_296_807b0460(this: usize) -> u32 {
    let object_c0 = read_u32(this + 0xC0) as usize;
    write_u8(object_c0 + 0x296, 1);
    object_c0 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B0470` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807b0470(this: usize) -> u32 {
    let object_c0 = read_u32(this + 0xC0) as usize;
    let field_297 = u32::from(read_u8(object_c0 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8083_3C60u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B04A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b04a0() {
}

/// Stores 2 fields, starting at `+0xB8F`.
///
/// # Original (untabled)
/// - Address: `0x807B04B0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_b8f_807b04b0() -> u32 {
    let pointer = read_u32(0x8042_9FB8) as usize;
    let pointer_2 = read_u32(0x8042_A2D8) as usize;
    let field_78 = read_u32(pointer + 0x78);
    write_u8(pointer_2 + 0xB8F, 1);
    write_u32(pointer_2 + 0xB50, field_78);
    field_78
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B04E0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_18_807b04e0(this: usize) -> u32 {
    let global = u32::from(read_u8(0x8042_A2DD));
    let pointer = read_u32(0x8042_A2D8) as usize;
    let chosen: u32;
    if global != 0 {
        let global_2 = u32::from(read_u8(0x8042_A2DC));
        let chosen_2: u32;
        if global_2 != 0 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    if chosen != 0 {
        return this as u32;
    }
    let field_b00 = read_u32(pointer + 0xB00);
    if (field_b00 as i32) >= (1u32 as i32) {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call4(method, (this + 0x74) as u32, platform::rel(0x8083_3C60u32), chosen, pointer as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0540() {
}

/// Calls `0x801017D0`.
///
/// # Original (untabled)
/// - Address: `0x807B0550` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_801017d0_807b0550() -> u32 {
    let result = call2(0x8010_17D0, 0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0560() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B0570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b0570() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807B0580` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807b0580() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B0590` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807b0590() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807B0A80` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807b0a80(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807B0AE0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807b0ae0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B0AF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807b0af0(this: usize) -> u32 {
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
/// - Address: `0x807B0B10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807b0b10(this: usize) -> u32 {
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
/// - Address: `0x807B0B30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807b0b30(this: usize) -> u32 {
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
/// - Address: `0x807B0B50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807b0b50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807B0B60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807b0b60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807B0B70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807b0b70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807B0B80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807b0b80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807B0B90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807b0b90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B0BA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807b0ba0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807B0BB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807b0bb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B0BC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807b0bc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1450` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807b1450(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807B14E0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_807b14e0() -> u32 {
    let result = call1(0x8016_28C0, 0x74);
    if result != 0 {
        call1(0x800E_19B0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_EBC8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1530` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800e1a20_807b1530(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807B1590` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b1590() -> u32 {
    let result = call1(0x8016_28C0, 0x3C8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_1700usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800067A0`.
///
/// # Original (untabled)
/// - Address: `0x807B15C0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800067a0_807b15c0(arg3: u32) -> u32 {
    let result = call1(0x8000_67A0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1620` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_800df4e0_807b1620() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    let chosen: u32;
    if result != 0 {
        chosen = 0;
    } else {
        call1(0x800E_52D0, result);
        chosen = 1;
    }
    chosen
}

/// Calls `0x8015F620`.
///
/// # Original (untabled)
/// - Address: `0x807B1670` (`d_basesNP`), 56 bytes.
pub unsafe fn forward_to_8015f620_807b1670() -> u32 {
    let result = call2(0x8015_F620, platform::rel(0x8083_3C90u32), 0);
    result.wrapping_sub(2).leading_zeros() >> 5
}

/// Calls `0x80C4F720`.
///
/// # Original (untabled)
/// - Address: `0x807B16B0` (`d_basesNP`), 48 bytes.
pub unsafe fn forward_to_80c4f720_807b16b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_F720usize), arg3.wrapping_add(0xB0));
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B16E0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807b16e0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807B_15C0u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1950` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_800c89a0_807b1950(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(0x8042_A1B4, 0);
        if arg3.wrapping_add(0xB0) != 0 {
            call2(0x800C_89A0, arg3.wrapping_add(0xB0), 0xFFFF_FFFF);
        }
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B19F0` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_801be2f0_807b19f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8031_5B98);
    if global == 0 {
        call2(0x801B_E2F0, 1, 0x8031_5B90);
    } else {
        let global_2 = read_u32(0x8042_A2E0);
        write_u32(0x8042_A2E0, global_2.wrapping_add(1));
        if global == 2 {
            let global_3 = read_u32(0x8042_A028);
            call1(0x800D_BEE0, global_3);
        }
        call1(0x801B_E2F0, 0);
    }
    let global_4 = u32::from(read_u8(0x8031_5B9E));
    let global_5 = u32::from(read_u8(0x8031_5B9F));
    call3(0x8008_EC90, global_4, global_5, 0x8037_3D7C);
    write_u8(0x8042_A21C, 1);
    let global_6 = read_u32(0x8042_9F50);
    call1(0x800B_5A60, global_6);
    write_u32(0x8042_A220, 0);
    call1(0x800B_0DB0, 0);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    let global_7 = u32::from(read_u8(0x8042_A1B0));
    if global_7 != 0 {
        write_u32(this + 0x3B8, 1);
    } else {
        write_u32(this + 0x3B8, 0x78);
    }
    write_u8(this + 0x390, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1B80` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80600510_807b1b80(this: usize) -> u32 {
    let field_3b8 = read_u32(this + 0x3B8);
    if field_3b8 != 0 {
        write_u32(this + 0x3B8, field_3b8.wrapping_sub(1));
        write_u32(this + 0x39C, field_3b8.wrapping_sub(1));
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x10) as usize;
    let result = call2(method, (this + 0x74) as u32, field_3b8);
    let result_2 = call1(platform::rel(0x8060_0510usize), result);
    if result_2 == 0 {
        call1(platform::rel(0x80C4_FB70usize), (this + 0xB0) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807B1BF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807b1bf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B1C00` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807b1c00() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B1E10` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_80c4fc60_807b1e10(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_FC60usize), arg3.wrapping_add(0xB0));
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global = u32::from(read_u16(0x8042_8730));
        if global != 5 {
            let result_2 = call1(platform::rel(0x807B_1EE0usize), arg3);
            if result_2 == 0 {
                return 0;
            }
            let result_3 = call1(platform::rel(0x807B_1C20usize), result_2);
            if result_3 == 0 {
                return 0;
            }
            write_u32(0x8042_A204, 0);
        } else {
            write_u8(0x8042_A1B0, 0);
        }
        chosen = 1;
    }
    chosen
}

/// Calls `0x80C4FC40`.
///
/// # Original (untabled)
/// - Address: `0x807B1EB0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80c4fc40_807b1eb0(arg3: u32) -> u32 {
    call1(platform::rel(0x80C4_FC40usize), arg3.wrapping_add(0xB0));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B1F20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b1f20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B1F30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b1f30() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B1FB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807b1fb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B1FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b1fc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B1FD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b1fd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2030() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2040` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2040() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B22C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b22c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B22D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b22d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B23A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b23a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2790` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2790() {
}

/// Writes fixed values, starting at `+0x3C4`.
///
/// # Original (untabled)
/// - Address: `0x807B2970` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_3c4_807b2970(this: usize) {
    write_u8(this + 0x3C4, 0);
    write_u8(this + 0x3C5, 0);
    write_u8(this + 0x3C6, 0);
    write_u8(this + 0x3C7, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2990` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2990() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2D30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2d30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2EB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2eb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B2EC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b2ec0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807B2F70` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807b2f70(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807B2FD0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807b2fd0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B2FE0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807b2fe0(this: usize) -> u32 {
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
/// - Address: `0x807B3000` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807b3000(this: usize) -> u32 {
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
/// - Address: `0x807B3020` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807b3020(this: usize) -> u32 {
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
/// - Address: `0x807B3040` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807b3040(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807B3050` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807b3050(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807B3060` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807b3060(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807B3070` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807b3070(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807B3080` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807b3080(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B3090` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807b3090(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807B30A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807b30a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B30B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807b30b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B3950` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807b3950(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807B39E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b39e0() -> u32 {
    let result = call1(0x8016_28C0, 0xCC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_3C70usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B3A50` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8008f620_807b3a50() -> u32 {
    let result = call1(0x8008_F620, 0x2D2);
    let chosen: u32;
    if result != 1 {
        chosen = 0;
    } else {
        let result_2 = call1(0x8008_F620, 0x2D6);
        let chosen_2: u32;
        if result_2 != 1 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x8008_F620, 0x2E6);
            let chosen_3: u32;
            if result_3 != 1 {
                chosen_3 = 0;
            } else {
                let global = read_u32(0x8042_9F80);
                let chosen_4: u32;
                if global & 0x10 == 0 {
                    let result_4 = call1(0x8008_F620, 0x2C8);
                    if result_4 == 1 {
                        return 1;
                    }
                    chosen_4 = 0;
                } else {
                    chosen_4 = 1;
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
/// - Address: `0x807B3B10` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_80162b00_807b3b10(this: usize) -> u32 {
    let result = call4(0x8016_2B00, 0x2D2, this as u32, 0, 0);
    write_u32(this + 0x74, result);
    let result_2 = call4(0x8016_2B00, 0x2D6, this as u32, 0, 0);
    write_u32(this + 0x78, result_2);
    let result_3 = call4(0x8016_2B00, 0x2E6, this as u32, 0, 0);
    write_u32(this + 0x7C, result_3);
    let global = read_u32(0x8042_9F80);
    if global & 0x10 == 0 {
        let result_4 = call4(0x8016_2B00, 0x2C8, this as u32, 0, 0);
        write_u32(this + 0x80, result_4);
    }
    1
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807B3BB0` (`d_basesNP`), 104 bytes.
pub unsafe fn test_state_807b3bb0(this: usize) -> u32 {
    let object_74 = read_u32(this + 0x74) as usize;
    let global = read_u32(0x8042_9F80);
    let object_78 = read_u32(this + 0x78) as usize;
    let object_7c = read_u32(this + 0x7C) as usize;
    if global & 0x10 == 0 {
        let object_80 = read_u32(this + 0x80) as usize;
        let field_91c = u32::from(read_u8(object_80 + 0x91C));
        if field_91c == 0 {
            return 0;
        }
    }
    let field_374 = u32::from(read_u8(object_74 + 0x374));
    if field_374 != 0 {
        let field_2d4 = u32::from(read_u8(object_78 + 0x2D4));
        if field_2d4 != 0 {
            let field_24c = u32::from(read_u8(object_7c + 0x24C));
            if field_24c != 0 {
                return 1;
            }
        }
    }
    0
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807B3C20` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807b3c20(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B3C50` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807b3c50() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807B_3A10u32));
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807B3D30` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807b3d30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B3E80` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8015f9f0_807b3e80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x8C) != 0 {
            if arg3.wrapping_add(0x8C) != 0 {
                if arg3.wrapping_add(0xA4) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0xA4), 0);
                }
            }
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B3F00` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_800e4850_807b3f00() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    call1(0x800B_0DB0, 0);
    let global = read_u32(0x8042_A2E0);
    write_u32(0x8042_A2E0, global.wrapping_add(1));
    call2(0x801B_E2F0, 1, global);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807B3F80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_807b3f80(this: usize) -> u32 {
    let object_8c = read_u32(this + 0x8C) as usize;
    let method = read_u32(object_8c + 0x10) as usize;
    call1(method, (this + 0x8C) as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807B3FB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807b3fb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B3FC0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807b3fc0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B3FE0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8008f610_807b3fe0() -> u32 {
    let result = call1(0x8008_F610, 0x2D2);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x8008_F610, 0x2D6);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x8008_F610, 0x2E6);
            let chosen_3: u32;
            if result_3 == 0 {
                chosen_3 = 0;
            } else {
                let global = read_u32(0x8042_9F80);
                let chosen_4: u32;
                if global & 0x10 == 0 {
                    let result_4 = call1(0x8008_F610, 0x2C8);
                    if result_4 != 0 {
                        return 1;
                    }
                    chosen_4 = 0;
                } else {
                    chosen_4 = 1;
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
/// - Address: `0x807B4070` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807b4070() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4080() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B4090` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_virtual_807b4090(this: usize) -> u32 {
    let global = read_u32(0x8042_9F80);
    if global & 0x10 != 0 {
        let object_8c = read_u32(this + 0x8C) as usize;
        let method_2 = read_u32(object_8c + 0x18) as usize;
        let result = call2(method_2, (this + 0x8C) as u32, platform::rel(0x8083_3F68u32));
        return result;
    }
    let object_8c_2 = read_u32(this + 0x8C) as usize;
    let method = read_u32(object_8c_2 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x8C) as u32, platform::rel(0x8083_3FE8u32));
    result_2
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B40D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807b40d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B40E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b40e0() {
}

/// Writes fixed values, starting at `+0x24E`.
///
/// # Original (untabled)
/// - Address: `0x807B40F0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_24e_807b40f0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u8(object_7c + 0x24E, 1);
    object_7c as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B4100` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807b4100(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let field_24d = u32::from(read_u8(object_7c + 0x24D));
    if field_24d == 0 {
        return this as u32;
    }
    let object_8c = read_u32(this + 0x8C) as usize;
    let method = read_u32(object_8c + 0x18) as usize;
    let result = call2(method, (this + 0x8C) as u32, platform::rel(0x8083_3FA8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4130` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4130() {
}

/// Calls `0x800E1E60`.
///
/// # Original (untabled)
/// - Address: `0x807B4140` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800e1e60_807b4140() -> u32 {
    let result = call3(0x800E_1E60, 0xB, 0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4150() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4160` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4160() {
}

/// Writes fixed values, starting at `+0x376`.
///
/// # Original (untabled)
/// - Address: `0x807B4170` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_376_807b4170(this: usize) -> u32 {
    let object_74 = read_u32(this + 0x74) as usize;
    write_u8(object_74 + 0x376, 1);
    object_74 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B4180` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807b4180(this: usize) -> u32 {
    let object_74 = read_u32(this + 0x74) as usize;
    let field_375 = u32::from(read_u8(object_74 + 0x375));
    if field_375 == 0 {
        return this as u32;
    }
    let object_8c = read_u32(this + 0x8C) as usize;
    let method = read_u32(object_8c + 0x18) as usize;
    let result = call2(method, (this + 0x8C) as u32, platform::rel(0x8083_4028u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B41B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b41b0() {
}

/// Writes fixed values, starting at `+0x2D5`.
///
/// # Original (untabled)
/// - Address: `0x807B41C0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_2d5_807b41c0(this: usize) -> u32 {
    let object_78 = read_u32(this + 0x78) as usize;
    write_u8(object_78 + 0x2D5, 1);
    write_u8(object_78 + 0x2D6, 1);
    write_u8(object_78 + 0x2E0, 1);
    object_78 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807B41E0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807b41e0(this: usize) -> u32 {
    let object_78 = read_u32(this + 0x78) as usize;
    let field_2d7 = u32::from(read_u8(object_78 + 0x2D7));
    if field_2d7 == 0 {
        return this as u32;
    }
    let object_8c = read_u32(this + 0x8C) as usize;
    let method = read_u32(object_8c + 0x18) as usize;
    let result = call2(method, (this + 0x8C) as u32, platform::rel(0x8083_4068u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4210() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B4260` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b4260() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807B4270` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807b4270(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807B42D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807b42d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B42E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807b42e0(this: usize) -> u32 {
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
/// - Address: `0x807B4300` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807b4300(this: usize) -> u32 {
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
/// - Address: `0x807B4320` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807b4320(this: usize) -> u32 {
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
/// - Address: `0x807B4340` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807b4340(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807B4350` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807b4350(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807B4360` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807b4360(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807B4370` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807b4370(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807B4380` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807b4380(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807B4390` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807b4390(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807B43A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807b43a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B43B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807b43b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B4950` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807b4950(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807B49E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b49e0() -> u32 {
    let result = call1(0x8016_28C0, 0x1A4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_4DE0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800DF4E0`.
///
/// # Original (untabled)
/// - Address: `0x807B4BB0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800df4e0_807b4bb0() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    result.leading_zeros() >> 5
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B4BF0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_800cd9c0_807b4bf0(this: usize) -> u32 {
    call5(0x800C_D9C0, 0x18B, this as u32, 0, 0, 0);
    call5(0x800C_D9C0, 0x18A, this as u32, 0, 0, 0);
    let result_3 = call4(0x8016_2B00, 0x2E9, this as u32, 0, 0);
    write_u32(this + 0xC8, result_3);
    1
}

/// Calls `0x80162A20`.
///
/// # Original (untabled)
/// - Address: `0x807B4C70` (`d_basesNP`), 96 bytes.
pub unsafe fn call_80162a20_807b4c70(this: usize) -> u32 {
    let result = call1(0x8016_2A20, this as u32);
    let chosen: u32;
    if result != 0 {
        chosen = 0;
    } else {
        let object_c8 = read_u32(this + 0xC8) as usize;
        let chosen_2: u32;
        if (object_c8 as u32) != 0 {
            let field_258 = u32::from(read_u8(object_c8 + 0x258));
            if field_258 != 0 {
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

/// Calls `0x8006A6F0`.
///
/// # Original (untabled)
/// - Address: `0x807B4D60` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8006a6f0_807b4d60(arg3: u32) -> u32 {
    call1(0x8006_A6F0, arg3);
    1
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807B4D90` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807b4d90(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B4DC0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807b4dc0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807B_4A10u32));
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B4ED0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807b4ed0(this: usize) {
    write_u32(this, 0);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807B4F40` (`d_basesNP`), 116 bytes.
pub unsafe fn destroy_807b4f40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x64), platform::rel(0x807B_4EE0u32), 4, 7);
        call2(0x8019_7380, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807B4FC0` (`d_basesNP`), 120 bytes.
pub unsafe fn destroy_807b4fc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x64), platform::rel(0x807B_4EE0u32), 4, 7);
            call2(0x8019_7380, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807B5040` (`d_basesNP`), 124 bytes.
pub unsafe fn destroy_807b5040(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x64), platform::rel(0x807B_4EE0u32), 4, 7);
                call2(0x8019_7380, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B50C0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_802dca98_807b50c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(0x8042_A1B8, 0);
        if arg3.wrapping_add(0xCC) != 0 {
            if arg3.wrapping_add(0xCC) != 0 {
                if arg3.wrapping_add(0xCC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x130), platform::rel(0x807B_4EE0u32), 4, 7);
                    call2(0x8019_7380, arg3.wrapping_add(0xCC), 0);
                }
            }
        }
        if arg3.wrapping_add(0x7C) != 0 {
            write_u32(0x8042_A008, 0);
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B5180` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_800e4850_807b5180(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x198, field_4 & 3);
    let pointer = read_u32(0x8042_A2D8) as usize;
    write_u8(pointer + 0xB90, 1);
    write_u32(stack, 0xFF);
    call4(0x800E_4850, stack as u32, pointer as u32, 1, field_4 & 3);
    call1(0x800B_0DB0, 0);
    call1(platform::rel(0x807B_5BF0usize), this as u32);
    call1(0x800E_4830, 1);
    let global = read_f32(platform::rel(0x807D_07E8usize));
    let global_2 = read_f32(platform::rel(0x807D_07ECusize));
    write_u32(this + 0xC0, 0);
    write_u32(this + 0xC4, 0);
    write_u32(this + 0x14C, 0);
    write_u32(this + 0x164, 0);
    write_u32(this + 0x150, 0);
    write_u32(this + 0x154, 0);
    write_u32(this + 0x158, 0);
    write_u32(this + 0x15C, 0);
    write_u32(this + 0x160, 0);
    write_u32(this + 0x168, 0);
    write_f32(this + 0x184, global);
    write_f32(this + 0x188, global);
    write_f32(this + 0x18C, global_2);
    write_u32(this + 0x194, 0xFFFF_FFFF);
    write_u8(this + 0x19C, 0);
    write_u8(this + 0x19D, 0);
    write_u8(this + 0x19E, 0);
    write_f32(this + 0x1A0, global);
    let method_call = platform::guest_fn!(0x801B_E2F0, fn(u32, u32, f32) -> u32);
    method_call(0, 0, global);
    1
}

/// Calls `0x800E1BE0`.
///
/// # Original (untabled)
/// - Address: `0x807B5260` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_800e1be0_807b5260(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B5A90` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807b5a90() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807B5BE0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807b5be0() -> u32 {
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807B62F0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b62f0() -> u32 {
    let result = call1(0x8016_28C0, 0x74);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_6320usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B6360` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800e1a20_807b6360(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B63C0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800b2fb0_807b63c0() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_3D68);
    if global == 2 {
        call1(0x800B_2FB0, 0x8037_3D60);
    }
    let global_2 = read_u32(0x8042_A2E0);
    write_u32(0x8042_A2E0, global_2.wrapping_add(1));
    call2(0x800B_0DB0, 0, global_2);
    call1(0x800E_1F70, 1);
    write_u32(stack, 0xFF);
    call1(0x800E_4850, stack as u32);
    1
}

/// Calls `0x800E1BE0`.
///
/// # Original (untabled)
/// - Address: `0x807B6430` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_800e1be0_807b6430(arg3: u32) -> u32 {
    let result = call1(0x800E_1BE0, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Calls `0x800BB780`.
///
/// # Original (untabled)
/// - Address: `0x807B6460` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800bb780_807b6460() -> u32 {
    let global = read_u32(0x8042_9F7C);
    call2(0x800B_B780, global, 0x8037_3D60);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B64A0` (`d_basesNP`), 48 bytes.
pub unsafe fn step_through_800e1f50_807b64a0() -> u32 {
    call1(0x800E_1F50, 0x1E);
    call1(0x800E_1F60, 0x1E);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807B64D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807b64d0() -> u32 {
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807B64E0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_807b64e0() -> u32 {
    let result = call1(0x8016_28C0, 0x74);
    if result != 0 {
        call1(0x800E_19B0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_FDD0u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B6530` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800e1a20_807b6530(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807B6590` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b6590() -> u32 {
    let result = call1(0x8016_28C0, 0x1218);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_73D0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 46 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B6700` (`d_basesNP`), 1188 bytes.
pub unsafe fn step_through_80101950_807b6700() -> u32 {
    // The original's frame of 0x210 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 130]);
    let stack = locals.as_mut_ptr() as usize;
    let global = u32::from(read_u8(platform::rel(0x8083_40A8usize)));
    if (global as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40A8usize), 1);
    }
    let global_2 = u32::from(read_u8(platform::rel(0x8083_40ADusize)));
    if (global_2 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40ADusize), 1);
    }
    let global_3 = u32::from(read_u8(platform::rel(0x8083_40B1usize)));
    if (global_3 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40B1usize), 1);
    }
    let global_4 = u32::from(read_u8(platform::rel(0x8083_40B5usize)));
    if (global_4 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40B5usize), 1);
    }
    let global_5 = u32::from(read_u8(platform::rel(0x8083_40B9usize)));
    if (global_5 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40B9usize), 1);
    }
    let global_6 = u32::from(read_u8(platform::rel(0x8083_40BDusize)));
    if (global_6 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40BDusize), 1);
    }
    let global_7 = u32::from(read_u8(platform::rel(0x8083_40C1usize)));
    if (global_7 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40C1usize), 1);
    }
    let global_8 = u32::from(read_u8(platform::rel(0x8083_40C5usize)));
    if (global_8 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_40C5usize), 1);
    }
    let result = call1(0x8010_1950, 0);
    let result_2 = call1(0x8016_4B40, result);
    call2(0x8016_9220, result_2, result.wrapping_add(0x70));
    call1(0x8016_4C10, 0);
    call1(0x802D_2F80, 0);
    call1(0x8016_4CD0, 0);
    let result_7 = call1(0x8016_4D60, 0);
    let result_8 = call1(0x8016_4E30, result_7);
    call1(0x8016_4E40, result_8);
    let global_9 = read_u32(0x8042_A208);
    if global_9 == 2 {
        let result_10 = call1(0x8016_4B30, 0x8043_0000);
        write_u32(stack + 4, result_10);
        call2(0x8025_40B0, (stack + 4) as u32, (stack + 0xD8) as u32);
        let local_e0 = read_f32(stack + 0xD8);
        let local_e4 = read_f32(stack + 0xDC);
        let local_e8 = read_f32(stack + 0xE0);
        let local_ec = read_f32(stack + 0xE4);
        let local_f0 = read_f32(stack + 0xE8);
        let local_f4 = read_f32(stack + 0xEC);
        write_f32(stack + 0xA8, local_e0);
        let local_f8 = read_f32(stack + 0xF0);
        write_f32(stack + 0xAC, local_e4);
        let local_fc = read_f32(stack + 0xF4);
        write_f32(stack + 0xB0, local_e8);
        let local_100 = read_f32(stack + 0xF8);
        write_f32(stack + 0xB4, local_ec);
        let local_104 = read_f32(stack + 0xFC);
        write_f32(stack + 0xB8, local_f0);
        let local_108 = read_f32(stack + 0x100);
        write_f32(stack + 0xBC, local_f4);
        let local_10c = read_f32(stack + 0x104);
        let pointer = read_u32(0x8042_9E00) as usize;
        write_f32(stack + 0xC0, local_f8);
        let global_10 = read_u32(0x8042_9DD0);
        write_f32(stack + 0xC4, local_fc);
        write_f32(stack + 0xC8, local_100);
        write_f32(stack + 0xCC, local_104);
        write_f32(stack + 0xD0, local_108);
        write_f32(stack + 0xD4, local_10c);
        let field_38 = read_f32(pointer + 0x38);
        let method_call = platform::guest_fn!(0x8007_89A0, fn(u32, u32, f32, f32, f32, f32, f32) -> f32);
        let result_12 = method_call(global_10, pointer as u32, local_10c, local_108, local_104, local_100, local_fc);
        if field_38 < result_12 {
            let pointer_2 = read_u32(0x8042_9DD0) as usize;
            let global_11 = read_f32(platform::rel(0x807D_0808usize));
            let field_8fea0 = read_f32(pointer_2 + 0x0008_FEA0);
            let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32) -> u32);
            method_call((stack + 0x38) as u32, (pointer_2 + 0x0009_0000) as u32, -field_8fea0, global_11, global_11);
            call3(0x801C_0540, (stack + 0xD8) as u32, (stack + 0x38) as u32, (stack + 0xD8) as u32);
        } else {
            let pointer_3 = read_u32(0x8042_9DD0) as usize;
            let global_12 = read_f32(platform::rel(0x807D_0808usize));
            let field_8fea0_2 = read_f32(pointer_3 + 0x0008_FEA0);
            let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32) -> u32);
            method_call((stack + 8) as u32, (pointer_3 + 0x0009_0000) as u32, field_8fea0_2, global_12, global_12);
            call3(0x801C_0540, (stack + 0xD8) as u32, (stack + 8) as u32, (stack + 0xD8) as u32);
        }
        let pointer_4 = read_u32(0x8042_9E00) as usize;
        let global_13 = read_u32(0x8042_9DD0);
        let field_38_2 = read_f32(pointer_4 + 0x38);
        let method_call = platform::guest_fn!(0x8007_89A0, fn(u32, u32) -> f32);
        let result_17 = method_call(global_13, pointer_4 as u32);
        if field_38_2 < result_17 {
            let result_18 = call2(0x8025_3BE0, (stack + 4) as u32, (stack + 0xD8) as u32);
            let result_19 = call1(0x801C_4EA0, result_18);
            let result_20 = call1(0x8016_4B10, result_19);
            let vtable = read_u32(result_20 as usize) as usize;
            let method_2 = read_u32(vtable + 0x1C) as usize;
            call4(method_2, result_20, platform::rel(0x807B_65C0u32), 0, 1);
            let result_22 = call1(0x8016_4D60, 0);
            let result_23 = call1(0x8016_4E30, result_22);
            let result_24 = call1(0x8016_4E40, result_23);
            let result_25 = call1(0x8016_4B10, result_24);
            let vtable_2 = read_u32(result_25 as usize) as usize;
            let method = read_u32(vtable_2 + 0x1C) as usize;
            let result_26 = call4(method, result_25, platform::rel(0x807B_6660u32), 0, 1);
            call1(0x801C_4EA0, result_26);
            call1(0x8016_4D60, 0);
        }
        call2(0x8025_4110, (stack + 4) as u32, (stack + 0x68) as u32);
        call1(0x801C_04D0, (stack + 0x108) as u32);
        call1(0x801C_04D0, (stack + 0x138) as u32);
        let local_9c = read_u32(stack + 0x94);
        write_u32(stack + 0x1A8, local_9c);
        let global_14 = read_f32(platform::rel(0x807D_0808usize));
        let global_15 = read_f32(platform::rel(0x807D_080Cusize));
        let local_94 = read_u32(stack + 0x8C);
        let local_e0_2 = read_u32(stack + 0xD8);
        let local_e4_2 = read_u32(stack + 0xDC);
        let local_e8_2 = read_u32(stack + 0xE0);
        let local_ec_2 = read_u32(stack + 0xE4);
        let local_f0_2 = read_u32(stack + 0xE8);
        let local_f4_2 = read_u32(stack + 0xEC);
        let local_f8_2 = read_u32(stack + 0xF0);
        let local_fc_2 = read_u32(stack + 0xF4);
        let local_100_2 = read_u32(stack + 0xF8);
        let local_104_2 = read_u32(stack + 0xFC);
        let local_108_2 = read_u32(stack + 0x100);
        let local_10c_2 = read_u32(stack + 0x104);
        let local_70 = read_u32(stack + 0x68);
        let local_74 = read_u32(stack + 0x6C);
        let local_78 = read_u32(stack + 0x70);
        let local_7c = read_u32(stack + 0x74);
        let local_80 = read_u32(stack + 0x78);
        let local_84 = read_u32(stack + 0x7C);
        let local_88 = read_u32(stack + 0x80);
        let local_8c = read_u32(stack + 0x84);
        let local_90 = read_u32(stack + 0x88);
        let local_98 = read_u32(stack + 0x90);
        write_u32(stack + 0x15C, local_94);
        let local_1b0 = read_u32(stack + 0x1A8);
        write_u8(stack + 0x168, 0);
        write_u32(stack + 0x16C, 0);
        write_u32(stack + 0x170, 0);
        write_u8(stack + 0x174, 1);
        write_u32(stack + 0x178, 0);
        write_f32(stack + 0x17C, global_14);
        write_f32(stack + 0x180, global_15);
        write_f32(stack + 0x184, global_14);
        write_f32(stack + 0x188, global_15);
        write_f32(stack + 0x190, global_14);
        write_f32(stack + 0x194, global_14);
        write_f32(stack + 0x198, global_14);
        write_f32(stack + 0x19C, global_14);
        write_u8(stack + 0x1A2, 0xFF);
        write_u8(stack + 0x1A1, 0xFF);
        write_u8(stack + 0x1A0, 0xFF);
        write_u8(stack + 0x1A3, 0xFF);
        write_u8(stack + 0x1A6, 0);
        write_u8(stack + 0x1A5, 0);
        write_u8(stack + 0x1A4, 0);
        write_u8(stack + 0x1A7, 0xFF);
        write_u32(stack + 0x108, local_e0_2);
        write_u32(stack + 0x10C, local_e4_2);
        write_u32(stack + 0x110, local_e8_2);
        write_u32(stack + 0x114, local_ec_2);
        write_u32(stack + 0x118, local_f0_2);
        write_u32(stack + 0x11C, local_f4_2);
        write_u32(stack + 0x120, local_f8_2);
        write_u32(stack + 0x124, local_fc_2);
        write_u32(stack + 0x128, local_100_2);
        write_u32(stack + 0x12C, local_104_2);
        write_u32(stack + 0x130, local_108_2);
        write_u32(stack + 0x134, local_10c_2);
        write_u32(stack + 0x138, local_70);
        write_u32(stack + 0x13C, local_74);
        write_u32(stack + 0x140, local_78);
        write_u32(stack + 0x144, local_7c);
        write_u32(stack + 0x148, local_80);
        write_u32(stack + 0x14C, local_84);
        write_u32(stack + 0x150, local_88);
        write_u32(stack + 0x154, local_8c);
        write_u32(stack + 0x158, local_90);
        write_u32(stack + 0x160, local_98);
        write_u32(stack + 0x164, local_1b0);
        let method_call = platform::guest_fn!(0x8009_3E50, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
        method_call((stack + 0x108) as u32, 0, 1, local_90, local_8c, local_88, local_84, local_80, global_14);
        call3(0x8009_3E50, (stack + 0x108) as u32, 0, 0);
        call2(0x8025_3BE0, (stack + 4) as u32, (stack + 0xA8) as u32);
    }
    let global_16 = read_u32(0x8042_A1C8);
    let result_35 = call1(platform::rel(0x807B_8B90usize), global_16);
    let result_36 = call1(0x8016_4B30, result_35);
    write_u32(stack, result_36);
    call1(0x8025_4340, stack as u32);
    call1(0x8025_44A0, stack as u32);
    let result_39 = call2(0x8009_3F10, 0, 6);
    let result_40 = call1(0x8016_3220, result_39);
    call1(0x8000_67B0, result_40);
    call2(0x8009_3F10, 0, 3);
    let result_43 = call2(0x8009_3F10, 0, 2);
    let result_44 = call1(0x8000_67C0, result_43);
    call1(0x8016_3170, result_44);
    let result_46 = call1(0x8016_4B90, 0);
    result_46
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807B6BB0` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807b6bb0(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Calls `0x800DF4E0`.
///
/// # Original (untabled)
/// - Address: `0x807B6FB0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800df4e0_807b6fb0() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    result.leading_zeros() >> 5
}

/// Calls `0x80162A20`.
///
/// # Original (untabled)
/// - Address: `0x807B72D0` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80162a20_807b72d0(this: usize) -> u32 {
    let result = call1(0x8016_2A20, this as u32);
    let chosen: u32;
    if result != 0 {
        chosen = 0;
    } else {
        let object_11e8 = read_u32(this + 0x11E8) as usize;
        let chosen_2: u32;
        if (object_11e8 as u32) != 0 {
            let field_2d8 = u32::from(read_u8(object_11e8 + 0x2D8));
            if field_2d8 != 0 {
                let object_11ec = read_u32(this + 0x11EC) as usize;
                let chosen_3: u32;
                if (object_11ec as u32) != 0 {
                    let field_378 = u32::from(read_u8(object_11ec + 0x378));
                    if field_378 != 0 {
                        let object_11f0 = read_u32(this + 0x11F0) as usize;
                        let chosen_4: u32;
                        if (object_11f0 as u32) != 0 {
                            let field_a7c = u32::from(read_u8(object_11f0 + 0xA7C));
                            if field_a7c != 0 {
                                let object_11f4 = read_u32(this + 0x11F4) as usize;
                                let chosen_5: u32;
                                if (object_11f4 as u32) != 0 {
                                    let field_254 = u32::from(read_u8(object_11f4 + 0x254));
                                    if field_254 != 0 {
                                        let object_11fc = read_u32(this + 0x11FC) as usize;
                                        let chosen_6: u32;
                                        if (object_11fc as u32) != 0 {
                                            let field_278 = u32::from(read_u8(object_11fc + 0x278));
                                            if field_278 != 0 {
                                                return 1;
                                            }
                                            chosen_6 = 0;
                                        } else {
                                            chosen_6 = 1;
                                        }
                                        return chosen_6;
                                    }
                                    chosen_5 = 0;
                                } else {
                                    let object_11fc_2 = read_u32(this + 0x11FC) as usize;
                                    let chosen_7: u32;
                                    if (object_11fc_2 as u32) != 0 {
                                        let field_278_2 = u32::from(read_u8(object_11fc_2 + 0x278));
                                        if field_278_2 != 0 {
                                            return 1;
                                        }
                                        chosen_7 = 0;
                                    } else {
                                        chosen_7 = 1;
                                    }
                                    chosen_5 = chosen_7;
                                }
                                return chosen_5;
                            }
                            chosen_4 = 0;
                        } else {
                            let object_11f4_2 = read_u32(this + 0x11F4) as usize;
                            let chosen_8: u32;
                            if (object_11f4_2 as u32) != 0 {
                                let field_254_2 = u32::from(read_u8(object_11f4_2 + 0x254));
                                if field_254_2 != 0 {
                                    let object_11fc_3 = read_u32(this + 0x11FC) as usize;
                                    let chosen_9: u32;
                                    if (object_11fc_3 as u32) != 0 {
                                        let field_278_3 = u32::from(read_u8(object_11fc_3 + 0x278));
                                        if field_278_3 != 0 {
                                            return 1;
                                        }
                                        chosen_9 = 0;
                                    } else {
                                        chosen_9 = 1;
                                    }
                                    return chosen_9;
                                }
                                chosen_8 = 0;
                            } else {
                                let object_11fc_4 = read_u32(this + 0x11FC) as usize;
                                let chosen_10: u32;
                                if (object_11fc_4 as u32) != 0 {
                                    let field_278_4 = u32::from(read_u8(object_11fc_4 + 0x278));
                                    if field_278_4 != 0 {
                                        return 1;
                                    }
                                    chosen_10 = 0;
                                } else {
                                    chosen_10 = 1;
                                }
                                chosen_8 = chosen_10;
                            }
                            chosen_4 = chosen_8;
                        }
                        return chosen_4;
                    }
                    chosen_3 = 0;
                } else {
                    let object_11f0_2 = read_u32(this + 0x11F0) as usize;
                    let chosen_11: u32;
                    if (object_11f0_2 as u32) != 0 {
                        let field_a7c_2 = u32::from(read_u8(object_11f0_2 + 0xA7C));
                        if field_a7c_2 != 0 {
                            let object_11f4_3 = read_u32(this + 0x11F4) as usize;
                            let chosen_12: u32;
                            if (object_11f4_3 as u32) != 0 {
                                let field_254_3 = u32::from(read_u8(object_11f4_3 + 0x254));
                                if field_254_3 != 0 {
                                    let object_11fc_5 = read_u32(this + 0x11FC) as usize;
                                    let chosen_13: u32;
                                    if (object_11fc_5 as u32) != 0 {
                                        let field_278_5 = u32::from(read_u8(object_11fc_5 + 0x278));
                                        if field_278_5 != 0 {
                                            return 1;
                                        }
                                        chosen_13 = 0;
                                    } else {
                                        chosen_13 = 1;
                                    }
                                    return chosen_13;
                                }
                                chosen_12 = 0;
                            } else {
                                let object_11fc_6 = read_u32(this + 0x11FC) as usize;
                                let chosen_14: u32;
                                if (object_11fc_6 as u32) != 0 {
                                    let field_278_6 = u32::from(read_u8(object_11fc_6 + 0x278));
                                    if field_278_6 != 0 {
                                        return 1;
                                    }
                                    chosen_14 = 0;
                                } else {
                                    chosen_14 = 1;
                                }
                                chosen_12 = chosen_14;
                            }
                            return chosen_12;
                        }
                        chosen_11 = 0;
                    } else {
                        let object_11f4_4 = read_u32(this + 0x11F4) as usize;
                        let chosen_15: u32;
                        if (object_11f4_4 as u32) != 0 {
                            let field_254_4 = u32::from(read_u8(object_11f4_4 + 0x254));
                            if field_254_4 != 0 {
                                let object_11fc_7 = read_u32(this + 0x11FC) as usize;
                                let chosen_16: u32;
                                if (object_11fc_7 as u32) != 0 {
                                    let field_278_7 = u32::from(read_u8(object_11fc_7 + 0x278));
                                    if field_278_7 != 0 {
                                        return 1;
                                    }
                                    chosen_16 = 0;
                                } else {
                                    chosen_16 = 1;
                                }
                                return chosen_16;
                            }
                            chosen_15 = 0;
                        } else {
                            let object_11fc_8 = read_u32(this + 0x11FC) as usize;
                            let chosen_17: u32;
                            if (object_11fc_8 as u32) != 0 {
                                let field_278_8 = u32::from(read_u8(object_11fc_8 + 0x278));
                                if field_278_8 != 0 {
                                    return 1;
                                }
                                chosen_17 = 0;
                            } else {
                                chosen_17 = 1;
                            }
                            chosen_15 = chosen_17;
                        }
                        chosen_11 = chosen_15;
                    }
                    chosen_3 = chosen_11;
                }
                return chosen_3;
            }
            chosen_2 = 0;
        } else {
            let object_11ec_2 = read_u32(this + 0x11EC) as usize;
            let chosen_18: u32;
            if (object_11ec_2 as u32) != 0 {
                let field_378_2 = u32::from(read_u8(object_11ec_2 + 0x378));
                if field_378_2 != 0 {
                    let object_11f0_3 = read_u32(this + 0x11F0) as usize;
                    let chosen_19: u32;
                    if (object_11f0_3 as u32) != 0 {
                        let field_a7c_3 = u32::from(read_u8(object_11f0_3 + 0xA7C));
                        if field_a7c_3 != 0 {
                            let object_11f4_5 = read_u32(this + 0x11F4) as usize;
                            let chosen_20: u32;
                            if (object_11f4_5 as u32) != 0 {
                                let field_254_5 = u32::from(read_u8(object_11f4_5 + 0x254));
                                if field_254_5 != 0 {
                                    let object_11fc_9 = read_u32(this + 0x11FC) as usize;
                                    let chosen_21: u32;
                                    if (object_11fc_9 as u32) != 0 {
                                        let field_278_9 = u32::from(read_u8(object_11fc_9 + 0x278));
                                        if field_278_9 != 0 {
                                            return 1;
                                        }
                                        chosen_21 = 0;
                                    } else {
                                        chosen_21 = 1;
                                    }
                                    return chosen_21;
                                }
                                chosen_20 = 0;
                            } else {
                                let object_11fc_10 = read_u32(this + 0x11FC) as usize;
                                let chosen_22: u32;
                                if (object_11fc_10 as u32) != 0 {
                                    let field_278_10 = u32::from(read_u8(object_11fc_10 + 0x278));
                                    if field_278_10 != 0 {
                                        return 1;
                                    }
                                    chosen_22 = 0;
                                } else {
                                    chosen_22 = 1;
                                }
                                chosen_20 = chosen_22;
                            }
                            return chosen_20;
                        }
                        chosen_19 = 0;
                    } else {
                        let object_11f4_6 = read_u32(this + 0x11F4) as usize;
                        let chosen_23: u32;
                        if (object_11f4_6 as u32) != 0 {
                            let field_254_6 = u32::from(read_u8(object_11f4_6 + 0x254));
                            if field_254_6 != 0 {
                                let object_11fc_11 = read_u32(this + 0x11FC) as usize;
                                let chosen_24: u32;
                                if (object_11fc_11 as u32) != 0 {
                                    let field_278_11 = u32::from(read_u8(object_11fc_11 + 0x278));
                                    if field_278_11 != 0 {
                                        return 1;
                                    }
                                    chosen_24 = 0;
                                } else {
                                    chosen_24 = 1;
                                }
                                return chosen_24;
                            }
                            chosen_23 = 0;
                        } else {
                            let object_11fc_12 = read_u32(this + 0x11FC) as usize;
                            let chosen_25: u32;
                            if (object_11fc_12 as u32) != 0 {
                                let field_278_12 = u32::from(read_u8(object_11fc_12 + 0x278));
                                if field_278_12 != 0 {
                                    return 1;
                                }
                                chosen_25 = 0;
                            } else {
                                chosen_25 = 1;
                            }
                            chosen_23 = chosen_25;
                        }
                        chosen_19 = chosen_23;
                    }
                    return chosen_19;
                }
                chosen_18 = 0;
            } else {
                let object_11f0_4 = read_u32(this + 0x11F0) as usize;
                let chosen_26: u32;
                if (object_11f0_4 as u32) != 0 {
                    let field_a7c_4 = u32::from(read_u8(object_11f0_4 + 0xA7C));
                    if field_a7c_4 != 0 {
                        let object_11f4_7 = read_u32(this + 0x11F4) as usize;
                        let chosen_27: u32;
                        if (object_11f4_7 as u32) != 0 {
                            let field_254_7 = u32::from(read_u8(object_11f4_7 + 0x254));
                            if field_254_7 != 0 {
                                let object_11fc_13 = read_u32(this + 0x11FC) as usize;
                                let chosen_28: u32;
                                if (object_11fc_13 as u32) != 0 {
                                    let field_278_13 = u32::from(read_u8(object_11fc_13 + 0x278));
                                    if field_278_13 != 0 {
                                        return 1;
                                    }
                                    chosen_28 = 0;
                                } else {
                                    chosen_28 = 1;
                                }
                                return chosen_28;
                            }
                            chosen_27 = 0;
                        } else {
                            let object_11fc_14 = read_u32(this + 0x11FC) as usize;
                            let chosen_29: u32;
                            if (object_11fc_14 as u32) != 0 {
                                let field_278_14 = u32::from(read_u8(object_11fc_14 + 0x278));
                                if field_278_14 != 0 {
                                    return 1;
                                }
                                chosen_29 = 0;
                            } else {
                                chosen_29 = 1;
                            }
                            chosen_27 = chosen_29;
                        }
                        return chosen_27;
                    }
                    chosen_26 = 0;
                } else {
                    let object_11f4_8 = read_u32(this + 0x11F4) as usize;
                    let chosen_30: u32;
                    if (object_11f4_8 as u32) != 0 {
                        let field_254_8 = u32::from(read_u8(object_11f4_8 + 0x254));
                        if field_254_8 != 0 {
                            let object_11fc_15 = read_u32(this + 0x11FC) as usize;
                            let chosen_31: u32;
                            if (object_11fc_15 as u32) != 0 {
                                let field_278_15 = u32::from(read_u8(object_11fc_15 + 0x278));
                                if field_278_15 != 0 {
                                    return 1;
                                }
                                chosen_31 = 0;
                            } else {
                                chosen_31 = 1;
                            }
                            return chosen_31;
                        }
                        chosen_30 = 0;
                    } else {
                        let object_11fc_16 = read_u32(this + 0x11FC) as usize;
                        let chosen_32: u32;
                        if (object_11fc_16 as u32) != 0 {
                            let field_278_16 = u32::from(read_u8(object_11fc_16 + 0x278));
                            if field_278_16 != 0 {
                                return 1;
                            }
                            chosen_32 = 0;
                        } else {
                            chosen_32 = 1;
                        }
                        chosen_30 = chosen_32;
                    }
                    chosen_26 = chosen_30;
                }
                chosen_18 = chosen_26;
            }
            chosen_2 = chosen_18;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B73B0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807b73b0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807B_6700u32));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807B74F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807b74f0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B7740` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_807b8a90_807b7740(this: usize) -> u32 {
    call1(platform::rel(0x807B_8A90usize), this as u32);
    let global = u32::from(read_u8(0x8042_A21C));
    if global != 0 {
        call1(platform::rel(0x807B_84C0usize), this as u32);
    }
    let global_2 = read_u32(0x8042_A204);
    let chosen: u32;
    if global_2 == 0 {
        let result_3 = call1(0x801B_E2F0, 1);
        chosen = result_3;
    } else {
        let global_3 = read_u32(0x8042_A2E0);
        write_u32(0x8042_A2E0, global_3.wrapping_add(1));
        let result_4 = call2(0x801B_E2F0, 0, global_3);
        chosen = result_4;
    }
    call1(0x8006_A810, chosen);
    let global_4 = read_u32(0x8042_9FC0);
    call1(0x800C_FC80, global_4);
    call1(platform::rel(0x807B_7540usize), this as u32);
    write_u32(this + 0x1214, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B8370` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_800b3b50_807b8370(arg3: u32) -> u32 {
    let result = call1(0x800B_3B50, 0xFFFF_FFFF);
    let chosen: u32;
    if result == 0 {
        let result_2 = call1(0x800D_8EA0, arg3.wrapping_add(0x80));
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x807B83E0` (`d_basesNP`), 168 bytes.
pub unsafe fn run_member_807b83e0(this: usize) -> u32 {
    let field_74 = read_u32(this + 0x74);
    write_u32(this + 0x74, field_74.wrapping_add(1));
    call2(0x800D_0A70, (this + 0xC4) as u32, field_74);
    let field_1214 = read_u32(this + 0x1214);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_1214.wrapping_mul(0xC).wrapping_add(platform::rel(0x807D_0814u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807D_0814u32));
    let global = read_u32(0x8042_A204);
    if global == 4 {
        let result_3 = call1(0x800B_3B50, 0xFFFF_FFFF);
        if result_3 == 0 {
            let global_2 = read_u32(0x8042_9008);
            if global_2 != 0 {
                let global_3 = read_u32(0x8042_9008);
                write_u32(0x8042_9008, global_3.wrapping_sub(1));
                if global_3.wrapping_sub(1) == 0 {
                    call1(0x8010_18C0, 0x8042_9008);
                }
            }
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807B8490` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807b8490() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B84A0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807b84a0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B8ED0` (`d_basesNP`), 308 bytes.
pub unsafe fn step_through_800e74d0_807b8ed0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(0x8042_A1C8, 0);
        if arg3.wrapping_add(0xF74) != 0 {
            write_u32(0x8042_9EA0, 0);
        }
        if arg3.wrapping_add(0xF70) != 0 {
            write_u32(0x8042_A050, 0);
        }
        if arg3.wrapping_add(0xF6C) != 0 {
            write_u32(0x8042_9E18, 0);
        }
        call2(0x800E_74D0, arg3.wrapping_add(0xF6A), 0xFFFF_FFFF);
        call2(0x8009_2310, arg3.wrapping_add(0xF68), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x6A4) != 0 {
            write_u32(0x8042_A100, 0);
            call4(0x802D_CA98, arg3.wrapping_add(0x6A4), platform::rel(0x807B_7500u32), 0x1C, 0x50);
        }
        if arg3.wrapping_add(0x4A4) != 0 {
            write_u32(0x8042_9DC0, 0);
        }
        if arg3.wrapping_add(0x32C) != 0 {
            write_u32(0x8042_9F10, 0);
        }
        call2(0x8006_6420, arg3.wrapping_add(0xE4), 0xFFFF_FFFF);
        call2(0x800D_09D0, arg3.wrapping_add(0xC4), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x80) != 0 {
            write_u32(0x8042_A008, 0);
        }
        call2(0x800E_1A20, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807B9010` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807b9010() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_093Cusize));
    let global_2 = read_f32(platform::rel(0x807D_0940usize));
    let global_3 = read_f32(platform::rel(0x807D_0944usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_FE3Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_FE48usize), global);
    write_f32(platform::rel(0x8081_FE4Cusize), global_2);
    write_f32(platform::rel(0x8081_FE50usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x807B_90A0u32), platform::rel(0x8083_4098u32), platform::rel(0x8081_FE30u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_40A4usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807B90A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807b90a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_FE30u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807B90C0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807b90c0() -> u32 {
    let result = call1(0x8016_28C0, 0xEC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_9E40usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x8006A6F0`.
///
/// # Original (untabled)
/// - Address: `0x807B9460` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8006a6f0_807b9460(arg3: u32) -> u32 {
    call1(0x8006_A6F0, arg3);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B9490` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_80092fd0_807b9490() -> u32 {
    let global = read_u32(0x8042_A44C);
    let result = call3(0x8009_2FD0, 1, 0, global);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global_2 = read_u32(0x8042_A44C);
        let result_2 = call3(0x8009_30A0, 1, 0, global_2);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            call3(0x8009_3440, 1, result, result_2);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B9710` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800df4e0_807b9710() -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    if result == 0 {
        let result_2 = call1(0x8006_A760, result);
        if result_2 != 0 {
            return 1;
        }
    }
    0
}

/// Calls `0x8006A760`.
///
/// # Original (untabled)
/// - Address: `0x807B9760` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8006a760_807b9760(arg3: u32) -> u32 {
    let result = call1(0x8006_A760, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807B9A20` (`d_basesNP`), 228 bytes.
pub unsafe fn test_state_807b9a20(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let pointer = read_u32(platform::rel(0x8083_4470usize)) as usize;
    let field_d38 = u32::from(read_u8(object_7c + 0xD38));
    let object_c0 = read_u32(pointer + 0xC0) as usize;
    let object_c4 = read_u32(pointer + 0xC4) as usize;
    let object_bc = read_u32(pointer + 0xBC) as usize;
    let object_ac = read_u32(pointer + 0xAC) as usize;
    let object_b0 = read_u32(pointer + 0xB0) as usize;
    let object_b4 = read_u32(pointer + 0xB4) as usize;
    let object_b8 = read_u32(pointer + 0xB8) as usize;
    let object_528 = read_u32(pointer + 0x528) as usize;
    let object_52c = read_u32(pointer + 0x52C) as usize;
    let object_530 = read_u32(pointer + 0x530) as usize;
    if field_d38 != 0 {
        let field_53c = u32::from(read_u8(pointer + 0x53C));
        if field_53c != 0 {
            let field_2b2 = u32::from(read_u8(object_c0 + 0x2B2));
            if field_2b2 != 0 {
                let field_228 = u32::from(read_u8(object_c4 + 0x228));
                if field_228 != 0 {
                    let field_b4c = u32::from(read_u8(object_bc + 0xB4C));
                    if field_b4c != 0 {
                        let field_270 = u32::from(read_u8(object_ac + 0x270));
                        if field_270 != 0 {
                            let field_8dc = u32::from(read_u8(object_b4 + 0x8DC));
                            if field_8dc != 0 {
                                let field_260 = u32::from(read_u8(object_b8 + 0x260));
                                if field_260 != 0 {
                                    let field_67c = u32::from(read_u8(object_b0 + 0x67C));
                                    if field_67c != 0 {
                                        let field_278 = u32::from(read_u8(object_528 + 0x278));
                                        if field_278 != 0 {
                                            let field_2d4 = u32::from(read_u8(object_52c + 0x2D4));
                                            if field_2d4 != 0 {
                                                let field_294 = u32::from(read_u8(object_530 + 0x294));
                                                if field_294 != 0 {
                                                    return 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    0
}

/// Calls `0x800FE060`.
///
/// # Original (untabled)
/// - Address: `0x807B9B10` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_800fe060_807b9b10(arg3: u32) -> u32 {
    let result = call1(0x800F_E060, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B9CB0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_80162a20_807b9cb0(arg3: u32) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_2A20, arg3);
    let chosen: u32;
    if result != 0 {
        chosen = 0;
    } else {
        let global = read_u32(0x8042_A1A0);
        if global != 0 {
            call2(0x8010_0D90, stack as u32, global);
            let local_8 = read_f32(stack);
            let pointer = read_u32(0x8042_9C30) as usize;
            write_f32(pointer + 0x1B4, local_8);
            let local_c = read_f32(stack + 4);
            write_f32(pointer + 0x1B8, local_c);
            write_u8(pointer + 0x1C2, 1);
        }
        chosen = 1;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B9DA0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_800df4e0_807b9da0(arg3: u32) -> u32 {
    let global = read_u32(0x8042_A038);
    let result = call1(0x800D_F4E0, global.wrapping_add(4));
    let chosen: u32;
    if result != 0 {
        chosen = 0;
    } else {
        let global_2 = read_u32(0x8037_7C48);
        call1(0x8008_EB20, global_2);
        let result_3 = call1(platform::rel(0x807B_A920usize), arg3);
        let result_4 = call1(0x8008_EBE0, result_3);
        call1(platform::rel(0x807B_AF50usize), result_4);
        write_u8(0x8042_A24F, 1);
        chosen = 1;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807B9E20` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_807b9e20() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, platform::rel(0x807B_90F0u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807B9EB0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_800e1a20_807b9eb0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        write_u32(this + 0x60, platform::rel(0x8082_0BC8u32));
        let global = u32::from(read_u8(0x8042_A24D));
        let global_2 = u32::from(read_u8(0x8042_A24E));
        write_u8(0x8042_9045, global as u8);
        write_u8(0x8042_9046, global_2 as u8);
        write_u32(0x8042_A234, 0);
        call7(0x800E_1A20, this as u32, 0, 0x8043_0000, 0x8043_0000, global_2, 0x8043_0000, global);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BA0D0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_801031b0_807ba0d0(arg3: u32) -> u32 {
    let global = read_u32(0x8042_A26C);
    let pointer = read_u32(0x8042_9F7C) as usize;
    if global != 0 {
        if (pointer as u32) != 0 {
            let field_394 = u32::from(read_u8(pointer + 0x394));
            if field_394 == 0 {
                call2(0x8010_31B0, global, global);
                let result_2 = call1(0x800E_1BE0, arg3);
                let chosen: u32;
                if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
                    chosen = 0;
                } else {
                    chosen = 1;
                }
                let global_2 = read_u32(0x8042_A254);
                if global_2 == 0 {
                    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                        call1(platform::rel(0x807B_B0D0usize), 0x8043_0000);
                    }
                }
                write_u32(0x8042_A254, (0u32.wrapping_sub(result_2) | result_2) >> 31);
                return chosen;
            }
        }
        if (pointer as u32) == 0 {
            call2(0x8010_31B0, global, global);
        }
    }
    let result_5 = call1(0x800E_1BE0, arg3);
    let chosen_2: u32;
    if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
        chosen_2 = 0;
    } else {
        chosen_2 = 1;
    }
    let global_3 = read_u32(0x8042_A254);
    if global_3 == 0 {
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            call1(platform::rel(0x807B_B0D0usize), 0x8043_0000);
        }
    }
    write_u32(0x8042_A254, (0u32.wrapping_sub(result_5) | result_5) >> 31);
    chosen_2
}

/// Calls `0x801045A0`.
///
/// # Original (untabled)
/// - Address: `0x807BA190` (`d_basesNP`), 44 bytes.
pub unsafe fn call_801045a0_807ba190() -> u32 {
    let global = read_u32(0x8042_A27C);
    call1(0x8010_45A0, global);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807BA1C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807ba1c0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807BA1D0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_0_807ba1d0() -> u32 {
    let pointer = read_u32(0x8042_9F58) as usize;
    write_u32(pointer, 0);
    pointer as u32
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807BB0E0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807bb0e0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_0960usize));
    let global_2 = read_f32(platform::rel(0x807D_0964usize));
    let global_3 = read_f32(platform::rel(0x807D_0968usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8082_0674usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8082_0680usize), global);
    write_f32(platform::rel(0x8082_0684usize), global_2);
    write_f32(platform::rel(0x8082_0688usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x807B_B170u32), platform::rel(0x8083_40D0u32), platform::rel(0x8082_0668u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_40DCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807BB170` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807bb170() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_0668u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807BB190` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807bb190() -> u32 {
    let result = call1(0x8016_28C0, 0x2BC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_B1C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BB3C0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_807bb3c0(arg3: u32, arg4: u32) {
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

/// Calls `0x807BB510`.
///
/// # Original (untabled)
/// - Address: `0x807BB450` (`d_basesNP`), 184 bytes.
pub unsafe fn call_807bb510_807bb450(this: usize) -> u32 {
    let field_2b2 = u32::from(read_u8(this + 0x2B2));
    let chosen: u32;
    if field_2b2 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x807B_B510usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x80, 0x10);
            let object_270 = read_u32(this + 0x270) as usize;
            let field_bb = u32::from(read_u8(object_270 + 0xBB));
            write_u8(object_270 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x2A9, 0);
            write_u8(this + 0x2AA, 0);
            write_u8(this + 0x2AB, 0);
            write_u8(this + 0x2AC, 0);
            write_u8(this + 0x2AD, 0);
            write_u8(this + 0x2AE, 0);
            write_u8(this + 0x2AF, 0);
            write_u8(this + 0x2B0, 0);
            write_u8(this + 0x2B1, 0);
            write_u8(this + 0x2A8, 1);
            write_u32(this + 0x27C, 0);
            write_u8(this + 0x2B2, 1);
            write_u32(this + 0x294, 8);
            write_u8(this + 0x2B7, 0);
            write_u8(this + 0x2B8, 0);
            write_u32(this + 0x2A0, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BB5F0` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8006c5c0_807bb5f0(arg3: u32) -> u32 {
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
/// - Address: `0x807BB6B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807bb6b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x807BB6C0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_807bb6c0(this: usize) -> u32 {
    let field_2b2 = u32::from(read_u8(this + 0x2B2));
    if field_2b2 != 0 {
        let field_2b3 = u32::from(read_u8(this + 0x2B3));
        if field_2b3 != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x807BB700` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_807bb700(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807BBD10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807bbd10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x2CA`.
///
/// # Original (untabled)
/// - Address: `0x807BBD80` (`d_basesNP`), 156 bytes.
pub unsafe fn reset_2ca_807bbd80(this: usize) {
    let object_248 = read_u32(this + 0x248) as usize;
    write_u16(object_248 + 0x2CA, 0x50);
    let object_248_2 = read_u32(this + 0x248) as usize;
    write_u32(object_248_2 + 0x2D0, 3);
    let object_24c = read_u32(this + 0x24C) as usize;
    write_u16(object_24c + 0x2CA, 0x50);
    let object_24c_2 = read_u32(this + 0x24C) as usize;
    write_u32(object_24c_2 + 0x2D0, 3);
    let object_250 = read_u32(this + 0x250) as usize;
    write_u16(object_250 + 0x2CA, 0x50);
    let object_250_2 = read_u32(this + 0x250) as usize;
    write_u32(object_250_2 + 0x2D0, 3);
    let object_254 = read_u32(this + 0x254) as usize;
    write_u16(object_254 + 0x2CA, 0x50);
    let object_254_2 = read_u32(this + 0x254) as usize;
    write_u32(object_254_2 + 0x2D0, 3);
    let object_258 = read_u32(this + 0x258) as usize;
    write_u16(object_258 + 0x2CA, 0x50);
    let object_258_2 = read_u32(this + 0x258) as usize;
    write_u32(object_258_2 + 0x2D0, 3);
    let object_25c = read_u32(this + 0x25C) as usize;
    write_u16(object_25c + 0x2CA, 0x50);
    let object_25c_2 = read_u32(this + 0x25C) as usize;
    write_u32(object_25c_2 + 0x2D0, 3);
    let object_260 = read_u32(this + 0x260) as usize;
    write_u16(object_260 + 0x2CA, 0x50);
    let object_260_2 = read_u32(this + 0x260) as usize;
    write_u32(object_260_2 + 0x2D0, 3);
    let object_264 = read_u32(this + 0x264) as usize;
    write_u16(object_264 + 0x2CA, 0x50);
    let object_264_2 = read_u32(this + 0x264) as usize;
    write_u32(object_264_2 + 0x2D0, 3);
    let object_268 = read_u32(this + 0x268) as usize;
    write_u16(object_268 + 0x2CA, 0x50);
    let object_268_2 = read_u32(this + 0x268) as usize;
    write_u32(object_268_2 + 0x2D0, 3);
}

/// Stores 2 fields, starting at `+0x22A`.
///
/// # Original (untabled)
/// - Address: `0x807BC070` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_22a_807bc070(this: usize) -> u32 {
    let field_2b0 = u32::from(read_u8(this + 0x2B0));
    let object_26c = read_u32(this + 0x26C) as usize;
    write_u8(object_26c + 0x22A, 1);
    write_u8(object_26c + 0x22B, field_2b0 as u8);
    object_26c as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BC1F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bc1f0() {
}

/// Writes fixed values, starting at `+0x284`.
///
/// # Original (untabled)
/// - Address: `0x807BC200` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_284_807bc200(this: usize) -> u32 {
    let field_27c = read_u32(this + 0x27C);
    let object_248 = read_u32((((this as u32).wrapping_add(field_27c << 2)).wrapping_add(0x248)) as usize) as usize;
    write_u32(object_248 + 0x284, 0);
    object_248 as u32
}

/// Writes fixed values, starting at `+0x26C`.
///
/// # Original (untabled)
/// - Address: `0x807BC2C0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_26c_807bc2c0(this: usize) -> u32 {
    let field_27c = read_u32(this + 0x27C);
    let object_248 = read_u32((((this as u32).wrapping_add(field_27c << 2)).wrapping_add(0x248)) as usize) as usize;
    write_u32(object_248 + 0x26C, 1);
    object_248 as u32
}

/// Writes fixed values, starting at `+0x277`.
///
/// # Original (untabled)
/// - Address: `0x807BC2E0` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_277_807bc2e0(this: usize) -> u32 {
    let field_27c = read_u32(this + 0x27C);
    if field_27c == 8 {
        return this as u32;
    }
    let object_248 = read_u32((((this as u32).wrapping_add(field_27c << 2)).wrapping_add(0x248)) as usize) as usize;
    write_u8(object_248 + 0x277, 1);
    object_248 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BC5C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bc5c0() {
}

/// Stores 2 fields, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807BC7C0` (`d_basesNP`), 20 bytes.
pub unsafe fn copy_into_28c_807bc7c0(this: usize) {
    let field_27c = read_u32(this + 0x27C);
    write_u32(this + 0x28C, 0);
    write_u32(this + 0x288, field_27c);
}

/// Stores to `+0x230`.
///
/// # Original (untabled)
/// - Address: `0x807BC9D0` (`d_basesNP`), 20 bytes.
pub unsafe fn set_230_807bc9d0(this: usize) -> u32 {
    let field_27c = read_u32(this + 0x27C);
    let object_26c = read_u32(this + 0x26C) as usize;
    write_u32(object_26c + 0x230, field_27c.wrapping_add(1));
    object_26c as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BC9F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bc9f0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BCA00` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_807bbca0_807bca00(this: usize) -> u32 {
    let field_2b4 = u32::from(read_u8(this + 0x2B4));
    let global = read_u32(0x8042_9F50);
    if field_2b4 != 0 {
        let global_2 = read_u32(0x8042_A464);
        let object_4 = read_u32(((global.wrapping_add(global_2 << 2)).wrapping_add(4)) as usize) as usize;
        let field_14 = read_u32(object_4 + 0x14);
        if field_14 & 4 == 0 {
            let object_20c = read_u32(this + 0x20C) as usize;
            let method = read_u32(object_20c + 0x18) as usize;
            let result = call3(method, (this + 0x20C) as u32, platform::rel(0x8083_4178u32), global);
            return result;
        }
        let result_2 = call3(platform::rel(0x807B_BCA0usize), this as u32, object_4 as u32, global);
        return result_2;
    }
    let global_3 = read_u32(0x8042_A464);
    let object_4_2 = read_u32(((global.wrapping_add(global_3 << 2)).wrapping_add(4)) as usize) as usize;
    let field_14_2 = read_u32(object_4_2 + 0x14);
    if field_14_2 & 8 != 0 {
        let result_3 = call3(platform::rel(0x807B_BCA0usize), this as u32, object_4_2 as u32, global);
        return result_3;
    }
    let object_20c_2 = read_u32(this + 0x20C) as usize;
    let method_2 = read_u32(object_20c_2 + 0x18) as usize;
    let result_4 = call3(method_2, (this + 0x20C) as u32, platform::rel(0x8083_4178u32), global);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCA80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bca80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bcd60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bcd70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCD80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bcd80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCD90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bcd90() {
}

/// Writes fixed values, starting at `+0x290`.
///
/// # Original (untabled)
/// - Address: `0x807BCDA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_290_807bcda0(this: usize) {
    write_u32(this + 0x290, 0x1E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807BCDB0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_slot_18_807bcdb0(this: usize) -> u32 {
    let field_2b8 = u32::from(read_u8(this + 0x2B8));
    if field_2b8 == 0 {
        return this as u32;
    }
    let field_290 = read_u32(this + 0x290);
    if field_290 != 0 {
        write_u32(this + 0x290, field_290.wrapping_sub(1));
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8083_43B8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCDF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bcdf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807BCED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807bced0() {
}

/// Writes fixed values, starting at `+0x290`.
///
/// # Original (untabled)
/// - Address: `0x807BCEE0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_290_807bcee0(this: usize) {
    write_u32(this + 0x290, 0xB4);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807BCEF0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_807bcef0(this: usize) -> u32 {
    let field_290 = read_u32(this + 0x290);
    if field_290 != 0 {
        write_u32(this + 0x290, field_290.wrapping_sub(1));
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8083_4338u32));
    result
}

/// Writes fixed values, starting at `+0x2B8`.
///
/// # Original (untabled)
/// - Address: `0x807BCF30` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2b8_807bcf30(this: usize) {
    write_u8(this + 0x2B8, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807BCF40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807bcf40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807BCF50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807bcf50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807BCF60` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807bcf60(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807BCFC0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807bcfc0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807BCFD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807bcfd0(this: usize) -> u32 {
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
/// - Address: `0x807BCFF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807bcff0(this: usize) -> u32 {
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
/// - Address: `0x807BD010` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807bd010(this: usize) -> u32 {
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
/// - Address: `0x807BD030` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807bd030(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807BD040` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807bd040(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807BD050` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807bd050(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807BD060` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807bd060(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807BD070` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807bd070(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807BD080` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807bd080(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BDCD0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807bdcd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807BDD60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807bdd60() -> u32 {
    let result = call1(0x8016_28C0, 0x238);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_DD90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BDDE0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_807bdde0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BDE50` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_807bdf20_807bde50(this: usize) -> u32 {
    let field_228 = u32::from(read_u8(this + 0x228));
    let chosen: u32;
    if field_228 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x807B_DF20usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_208 = read_u32(this + 0x208) as usize;
            let field_bb = u32::from(read_u8(object_208 + 0xBB));
            write_u8(object_208 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            write_u8(this + 0x7C, 0x8A);
            let object_220 = read_u32(this + 0x220) as usize;
            write_u8(object_220 + 0xB8, 0);
            call5(0x800C_93D0, (this + 0x70) as u32, 1, 0, object_220 as u32, object_208 as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
            let object_224 = read_u32(this + 0x224) as usize;
            let field_30 = read_f32(object_224 + 0x30);
            write_f32(this + 0x234, field_30);
            write_u8(this + 0x228, 1);
            write_u8(this + 0x229, 0);
            write_u8(this + 0x22A, 0);
            write_u8(this + 0x22B, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BE030` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8006c5c0_807be030(arg3: u32) -> u32 {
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
/// - Address: `0x807BE0E0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_807be0e0(this: usize) -> u32 {
    let field_228 = u32::from(read_u8(this + 0x228));
    if field_228 != 0 {
        let field_229 = u32::from(read_u8(this + 0x229));
        if field_229 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x807BE120` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_807be120(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807BE490` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807be490() -> u32 {
    let result = call1(0x8016_28C0, 0x748);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807B_E4C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807BE670` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807be670(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls `0x80101940`.
///
/// # Original (untabled)
/// - Address: `0x807BE9A0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80101940_807be9a0(this: usize) -> u32 {
    let field_4a8 = read_u32(this + 0x4A8);
    call2(0x8010_1940, field_4a8, 0);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807BE9D0` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_801015e0_807be9d0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    call1(platform::rel(0x807B_EAF0usize), this as u32);
    call1(platform::rel(0x807B_EF60usize), this as u32);
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807C1490` (`d_basesNP`), 1252 bytes.
pub unsafe fn call_80600160_807c1490() -> u32 {
    // The original's frame of 0x200 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 126]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807D_0B58usize));
    let global_3 = read_f32(platform::rel(0x807D_0B5Cusize));
    let global_4 = read_f32(platform::rel(0x807D_0B60usize));
    write_u32(platform::rel(0x8082_14FCusize), global);
    write_f32(stack + 0x1E0, global_2);
    write_f32(stack + 0x1E4, global_3);
    write_f32(stack + 0x1E8, global_4);
    write_f32(platform::rel(0x8082_1508usize), global_2);
    write_f32(platform::rel(0x8082_150Cusize), global_3);
    write_f32(platform::rel(0x8082_1510usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x807C_1980u32), platform::rel(0x8083_4430u32), platform::rel(0x8082_14F0u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_4458usize)));
    let global_6 = read_f32(platform::rel(0x807D_0A6Cusize));
    let global_7 = read_u32(0x8042_CF84);
    let global_8 = read_f32(platform::rel(0x807D_0AC8usize));
    write_u32(platform::rel(0x8083_443Cusize), global_7);
    write_f32(platform::rel(0x8083_4440usize), global_6);
    write_f32(platform::rel(0x8083_4444usize), global_8);
    write_f32(platform::rel(0x8083_4448usize), global_6);
    write_f32(platform::rel(0x8083_444Cusize), global_6);
    write_f32(platform::rel(0x8083_4450usize), global_6);
    write_f32(platform::rel(0x8083_4454usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_9 = read_f32(platform::rel(0x807D_0B68usize));
        let global_10 = read_f32(platform::rel(0x807D_0B70usize));
        let global_11 = read_f32(platform::rel(0x807D_0B64usize));
        let global_12 = read_f32(platform::rel(0x807D_0B6Cusize));
        let global_13 = read_f32(platform::rel(0x807D_0B74usize));
        let global_14 = read_f32(platform::rel(0x807D_0B78usize));
        let global_15 = read_f32(0x8037_7DD0);
        let global_16 = read_f32(0x8037_7DCC);
        let global_17 = read_f32(0x8037_7DC8);
        write_f32(platform::rel(0x8082_154Cusize), global_6);
        write_f32(platform::rel(0x8082_1550usize), global_6);
        write_f32(platform::rel(0x8082_1554usize), global_6);
        write_f32(platform::rel(0x8082_157Cusize), global_17);
        write_f32(platform::rel(0x8082_1580usize), global_16);
        write_f32(platform::rel(0x8082_1584usize), global_15);
        write_f32(stack + 0x1D4, global_6);
        write_f32(stack + 0x1D8, global_11);
        write_f32(stack + 0x1DC, global_9);
        write_f32(platform::rel(0x8082_15F0usize), global_6);
        write_f32(platform::rel(0x8082_15F4usize), global_11);
        write_f32(platform::rel(0x8082_15F8usize), global_9);
        write_f32(stack + 0x1C8, global_6);
        write_f32(stack + 0x1CC, global_12);
        write_f32(stack + 0x1D0, global_10);
        write_f32(platform::rel(0x8082_15FCusize), global_6);
        write_f32(platform::rel(0x8082_1600usize), global_12);
        write_f32(platform::rel(0x8082_1604usize), global_10);
        write_f32(stack + 0x1BC, global_6);
        write_f32(stack + 0x1C0, global_13);
        write_f32(stack + 0x1C4, global_9);
        write_f32(platform::rel(0x8082_1610usize), global_6);
        write_f32(platform::rel(0x8082_1614usize), global_13);
        write_f32(platform::rel(0x8082_1618usize), global_9);
        write_f32(stack + 0x1B0, global_6);
        write_f32(stack + 0x1B4, global_14);
        write_f32(stack + 0x1B8, global_10);
        write_f32(platform::rel(0x8082_161Cusize), global_6);
        write_f32(platform::rel(0x8082_1620usize), global_14);
        write_f32(platform::rel(0x8082_1624usize), global_10);
        write_f32(stack + 0x1A4, global_6);
        write_f32(stack + 0x1A8, global_11);
        write_f32(stack + 0x1AC, global_9);
        write_f32(platform::rel(0x8082_1630usize), global_6);
        write_f32(platform::rel(0x8082_1634usize), global_11);
        write_f32(platform::rel(0x8082_1638usize), global_9);
        write_f32(stack + 0x198, global_6);
        write_f32(stack + 0x19C, global_12);
        write_f32(stack + 0x1A0, global_10);
        write_f32(platform::rel(0x8082_163Cusize), global_6);
        write_f32(platform::rel(0x8082_1640usize), global_12);
        write_f32(platform::rel(0x8082_1644usize), global_10);
        write_f32(stack + 0x18C, global_6);
        write_f32(stack + 0x190, global_13);
        write_f32(stack + 0x194, global_9);
        write_f32(platform::rel(0x8082_1650usize), global_6);
        write_f32(platform::rel(0x8082_1654usize), global_13);
        write_f32(platform::rel(0x8082_1658usize), global_9);
        write_f32(stack + 0x180, global_6);
        write_f32(stack + 0x184, global_14);
        write_f32(stack + 0x188, global_10);
        write_f32(platform::rel(0x8082_165Cusize), global_6);
        write_f32(platform::rel(0x8082_1660usize), global_14);
        write_f32(platform::rel(0x8082_1664usize), global_10);
        write_f32(stack + 0x174, global_6);
        write_f32(stack + 0x178, global_11);
        write_f32(stack + 0x17C, global_9);
        write_f32(platform::rel(0x8082_1670usize), global_6);
        write_f32(platform::rel(0x8082_1674usize), global_11);
        write_f32(platform::rel(0x8082_1678usize), global_9);
        write_f32(stack + 0x168, global_6);
        write_f32(stack + 0x16C, global_12);
        write_f32(stack + 0x170, global_10);
        write_f32(platform::rel(0x8082_167Cusize), global_6);
        write_f32(platform::rel(0x8082_1680usize), global_12);
        write_f32(platform::rel(0x8082_1684usize), global_10);
        write_f32(stack + 0x15C, global_6);
        write_f32(stack + 0x160, global_13);
        write_f32(stack + 0x164, global_9);
        write_f32(platform::rel(0x8082_1690usize), global_6);
        write_f32(platform::rel(0x8082_1694usize), global_13);
        write_f32(platform::rel(0x8082_1698usize), global_9);
        write_f32(stack + 0x150, global_6);
        write_f32(stack + 0x154, global_14);
        write_f32(stack + 0x158, global_10);
        write_f32(platform::rel(0x8082_169Cusize), global_6);
        let global_18 = read_f32(platform::rel(0x807D_0B7Cusize));
        let global_19 = read_f32(platform::rel(0x807D_0B80usize));
        write_f32(platform::rel(0x8082_16A0usize), global_14);
        write_f32(platform::rel(0x8082_16A4usize), global_10);
        write_f32(stack + 0x144, global_6);
        write_f32(stack + 0x148, global_11);
        write_f32(stack + 0x14C, global_9);
        write_f32(platform::rel(0x8082_16B0usize), global_6);
        write_f32(platform::rel(0x8082_16B4usize), global_11);
        write_f32(platform::rel(0x8082_16B8usize), global_9);
        write_f32(stack + 0x138, global_6);
        write_f32(stack + 0x13C, global_12);
        write_f32(stack + 0x140, global_10);
        write_f32(platform::rel(0x8082_16BCusize), global_6);
        write_f32(platform::rel(0x8082_16C0usize), global_12);
        write_f32(platform::rel(0x8082_16C4usize), global_10);
        write_f32(stack + 0x12C, global_6);
        write_f32(stack + 0x130, global_13);
        write_f32(stack + 0x134, global_9);
        write_f32(platform::rel(0x8082_16D0usize), global_6);
        write_f32(platform::rel(0x8082_16D4usize), global_13);
        write_f32(platform::rel(0x8082_16D8usize), global_9);
        write_f32(stack + 0x120, global_6);
        write_f32(stack + 0x124, global_14);
        write_f32(stack + 0x128, global_10);
        write_f32(platform::rel(0x8082_16DCusize), global_6);
        write_f32(platform::rel(0x8082_16E0usize), global_14);
        write_f32(platform::rel(0x8082_16E4usize), global_10);
        write_f32(stack + 0x114, global_6);
        write_f32(stack + 0x118, global_11);
        write_f32(stack + 0x11C, global_9);
        write_f32(platform::rel(0x8082_16F0usize), global_6);
        write_f32(platform::rel(0x8082_16F4usize), global_11);
        write_f32(platform::rel(0x8082_16F8usize), global_9);
        write_f32(stack + 0x108, global_6);
        write_f32(stack + 0x10C, global_12);
        write_f32(stack + 0x110, global_10);
        write_f32(platform::rel(0x8082_16FCusize), global_6);
        write_f32(platform::rel(0x8082_1700usize), global_12);
        write_f32(platform::rel(0x8082_1704usize), global_10);
        write_f32(stack + 0xFC, global_6);
        write_f32(stack + 0x100, global_13);
        write_f32(stack + 0x104, global_9);
        write_f32(platform::rel(0x8082_1710usize), global_6);
        write_f32(platform::rel(0x8082_1714usize), global_13);
        write_f32(platform::rel(0x8082_1718usize), global_9);
        write_f32(stack + 0xF0, global_6);
        write_f32(stack + 0xF4, global_14);
        write_f32(stack + 0xF8, global_10);
        write_f32(platform::rel(0x8082_171Cusize), global_6);
        write_f32(platform::rel(0x8082_1720usize), global_14);
        write_f32(platform::rel(0x8082_1724usize), global_10);
        write_f32(stack + 0xE4, global_6);
        write_f32(stack + 0xE8, global_18);
        write_f32(stack + 0xEC, global_19);
        write_f32(platform::rel(0x8082_1730usize), global_6);
        write_f32(platform::rel(0x8082_1734usize), global_18);
        write_f32(platform::rel(0x8082_1738usize), global_19);
        write_f32(stack + 0xD8, global_6);
        write_f32(stack + 0xDC, global_13);
        write_f32(stack + 0xE0, global_12);
        write_f32(platform::rel(0x8082_173Cusize), global_6);
        write_f32(platform::rel(0x8082_1740usize), global_13);
        write_f32(platform::rel(0x8082_1744usize), global_12);
        write_f32(stack + 0xCC, global_6);
        write_f32(stack + 0xD0, global_13);
        write_f32(stack + 0xD4, global_9);
        write_f32(platform::rel(0x8082_1750usize), global_6);
        write_f32(platform::rel(0x8082_1754usize), global_13);
        write_f32(platform::rel(0x8082_1758usize), global_9);
        write_f32(stack + 0xC0, global_6);
        write_f32(stack + 0xC4, global_14);
        write_f32(stack + 0xC8, global_10);
        write_f32(platform::rel(0x8082_175Cusize), global_6);
        write_f32(platform::rel(0x8082_1760usize), global_14);
        write_f32(platform::rel(0x8082_1764usize), global_10);
        write_f32(stack + 0xB4, global_6);
        write_f32(stack + 0xB8, global_11);
        write_f32(stack + 0xBC, global_9);
        write_f32(platform::rel(0x8082_1770usize), global_6);
        write_f32(platform::rel(0x8082_1774usize), global_11);
        write_f32(platform::rel(0x8082_1778usize), global_9);
        write_f32(stack + 0xA8, global_6);
        write_f32(stack + 0xAC, global_12);
        write_f32(stack + 0xB0, global_10);
        write_f32(platform::rel(0x8082_177Cusize), global_6);
        write_f32(platform::rel(0x8082_1780usize), global_12);
        write_f32(platform::rel(0x8082_1784usize), global_10);
        write_f32(stack + 0x9C, global_6);
        write_f32(stack + 0xA0, global_13);
        write_f32(stack + 0xA4, global_9);
        write_f32(platform::rel(0x8082_1790usize), global_6);
        write_f32(platform::rel(0x8082_1794usize), global_13);
        write_f32(platform::rel(0x8082_1798usize), global_9);
        write_f32(stack + 0x90, global_6);
        write_f32(stack + 0x94, global_14);
        write_f32(stack + 0x98, global_10);
        write_f32(platform::rel(0x8082_179Cusize), global_6);
        write_f32(platform::rel(0x8082_17A0usize), global_14);
        write_f32(platform::rel(0x8082_17A4usize), global_10);
        write_f32(stack + 0x84, global_6);
        write_f32(stack + 0x88, global_11);
        write_f32(stack + 0x8C, global_9);
        write_f32(platform::rel(0x8082_17B0usize), global_6);
        write_f32(platform::rel(0x8082_17B4usize), global_11);
        write_f32(platform::rel(0x8082_17B8usize), global_9);
        write_f32(stack + 0x78, global_6);
        write_f32(stack + 0x7C, global_12);
        write_f32(stack + 0x80, global_10);
        write_f32(platform::rel(0x8082_17BCusize), global_6);
        write_f32(platform::rel(0x8082_17C0usize), global_12);
        write_f32(platform::rel(0x8082_17C4usize), global_10);
        write_f32(stack + 0x6C, global_6);
        write_f32(stack + 0x70, global_13);
        write_f32(stack + 0x74, global_9);
        write_f32(platform::rel(0x8082_17D0usize), global_6);
        write_f32(platform::rel(0x8082_17D4usize), global_13);
        write_f32(platform::rel(0x8082_17D8usize), global_9);
        write_f32(stack + 0x60, global_6);
        write_f32(stack + 0x64, global_14);
        write_f32(stack + 0x68, global_10);
        write_f32(platform::rel(0x8082_17DCusize), global_6);
        write_f32(platform::rel(0x8082_17E0usize), global_14);
        write_f32(platform::rel(0x8082_17E4usize), global_10);
        write_f32(stack + 0x54, global_6);
        write_f32(stack + 0x58, global_11);
        write_f32(stack + 0x5C, global_9);
        write_f32(platform::rel(0x8082_17F0usize), global_6);
        write_f32(platform::rel(0x8082_17F4usize), global_11);
        write_f32(platform::rel(0x8082_17F8usize), global_9);
        write_f32(stack + 0x48, global_6);
        write_f32(stack + 0x4C, global_12);
        write_f32(stack + 0x50, global_10);
        write_f32(platform::rel(0x8082_17FCusize), global_6);
        write_f32(platform::rel(0x8082_1800usize), global_12);
        write_f32(platform::rel(0x8082_1804usize), global_10);
        write_f32(stack + 0x3C, global_6);
        write_f32(stack + 0x40, global_13);
        write_f32(stack + 0x44, global_9);
        write_f32(platform::rel(0x8082_1810usize), global_6);
        write_f32(platform::rel(0x8082_1814usize), global_13);
        write_f32(platform::rel(0x8082_1818usize), global_9);
        write_f32(stack + 0x30, global_6);
        write_f32(stack + 0x34, global_14);
        write_f32(stack + 0x38, global_10);
        write_f32(platform::rel(0x8082_181Cusize), global_6);
        write_f32(platform::rel(0x8082_1820usize), global_14);
        write_f32(platform::rel(0x8082_1824usize), global_10);
        write_f32(stack + 0x24, global_6);
        write_f32(stack + 0x28, global_11);
        write_f32(stack + 0x2C, global_9);
        write_f32(platform::rel(0x8082_1830usize), global_6);
        write_f32(platform::rel(0x8082_1834usize), global_11);
        write_f32(platform::rel(0x8082_1838usize), global_9);
        write_f32(stack + 0x18, global_6);
        write_f32(stack + 0x1C, global_12);
        write_f32(stack + 0x20, global_10);
        write_f32(platform::rel(0x8082_183Cusize), global_6);
        write_f32(platform::rel(0x8082_1840usize), global_12);
        write_f32(platform::rel(0x8082_1844usize), global_10);
        write_f32(stack + 0xC, global_6);
        write_f32(stack + 0x10, global_13);
        write_f32(stack + 0x14, global_9);
        write_f32(platform::rel(0x8082_1850usize), global_6);
        write_f32(platform::rel(0x8082_1854usize), global_13);
        write_f32(platform::rel(0x8082_1858usize), global_9);
        write_f32(stack, global_6);
        write_f32(stack + 4, global_14);
        write_f32(stack + 8, global_10);
        write_f32(platform::rel(0x8082_185Cusize), global_6);
        write_f32(platform::rel(0x8082_1860usize), global_14);
        write_f32(platform::rel(0x8082_1864usize), global_10);
        write_u8(platform::rel(0x8083_4458usize), 1);
        chosen = 0x8037_7DC8;
    } else {
        chosen = platform::rel(0x8083_444Cu32);
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807C1980` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807c1980() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_14F0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807C19A0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807c19a0() -> u32 {
    let result = call1(0x8016_28C0, 0x570);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807C_19D0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807C1AA0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807c1aa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C1BF0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_80010140_807c1bf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8083_4470usize), 0);
        call2(0x8001_0140, arg3.wrapping_add(0xC8), 0xFFFF_FFFF);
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C1D50` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8006c5c0_807c1d50(this: usize) -> u32 {
    let result = call1(0x8006_C5C0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global = read_u32(0x8042_A1A0);
        let chosen_2: u32;
        if global == 0 {
            chosen_2 = 0;
        } else {
            let object_518 = read_u32(this + 0x518) as usize;
            let field_260 = u32::from(read_u8(object_518 + 0x260));
            let chosen_3: u32;
            if field_260 == 0 {
                chosen_3 = 0;
            } else {
                let object_51c = read_u32(this + 0x51C) as usize;
                let field_260_2 = u32::from(read_u8(object_51c + 0x260));
                let chosen_4: u32;
                if field_260_2 == 0 {
                    chosen_4 = 0;
                } else {
                    let object_520 = read_u32(this + 0x520) as usize;
                    let field_260_3 = u32::from(read_u8(object_520 + 0x260));
                    let chosen_5: u32;
                    if field_260_3 == 0 {
                        chosen_5 = 0;
                    } else {
                        let object_524 = read_u32(this + 0x524) as usize;
                        let field_260_4 = u32::from(read_u8(object_524 + 0x260));
                        let chosen_6: u32;
                        if field_260_4 == 0 {
                            chosen_6 = 0;
                        } else {
                            let result_2 = call2(0x800B_3B50, 0xFFFF_FFFF, (this + 8) as u32);
                            chosen_6 = result_2.leading_zeros() >> 5;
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C1E20` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80799750_807c1e20(this: usize) -> u32 {
    let field_53c = u32::from(read_u8(this + 0x53C));
    if field_53c != 0 {
        let object_70 = read_u32(this + 0x70) as usize;
        let method = read_u32(object_70 + 0x10) as usize;
        call1(method, (this + 0x70) as u32);
        let global = read_u32(0x8042_A1A0);
        let result_2 = call1(platform::rel(0x8079_9750usize), global);
        let result_3 = call1(platform::rel(0x8079_95A0usize), global);
        call3(0x8001_25C0, (this + 0xC8) as u32, result_3, result_2);
        call1(0x8001_0950, (this + 0xC8) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807C1EC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_807c1ec0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80010B10`.
///
/// # Original (untabled)
/// - Address: `0x807C1ED0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_80010b10_807c1ed0(this: usize) -> u32 {
    let field_53c = u32::from(read_u8(this + 0x53C));
    if field_53c != 0 {
        call1(0x8001_0B10, (this + 0xC8) as u32);
    }
    1
}

/// Calls `0x80010B40`.
///
/// # Original (untabled)
/// - Address: `0x807C1F10` (`d_basesNP`), 208 bytes.
pub unsafe fn call_80010b40_807c1f10(this: usize) -> u32 {
    let result = call1(0x8001_0B40, (this + 0xC8) as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        write_u32(this + 0x518, 0);
        write_u32(this + 0x51C, 0);
        write_u32(this + 0x520, 0);
        write_u32(this + 0x524, 0);
        chosen = 1;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C1F70` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800b5400_807c1f70(_arg3: u32, arg4: u32) -> u32 {
    let global = read_u32(0x8042_A040);
    if arg4 == 0 {
        call1(0x800B_5400, 0x8043_0000);
    }
    call1(0x800E_1690, global);
    call1(0x800E_04B0, global);
    let chosen: u32;
    if arg4 != 0 {
        let result_4 = call1(0x800E_0D20, global);
        chosen = result_4;
    } else {
        let result_5 = call1(0x800E_0540, global);
        chosen = result_5;
    }
    chosen
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C2050` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807c2050(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2060` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C20D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c20d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C20E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c20e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2170() {
}

/// Writes fixed values, starting at `+0xAFC`.
///
/// # Original (untabled)
/// - Address: `0x807C2180` (`d_basesNP`), 40 bytes.
pub unsafe fn reset_afc_807c2180(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xAFC, 1);
    let object_52c = read_u32(this + 0x52C) as usize;
    write_u8(object_52c + 0x2D5, 1);
    write_u8(object_52c + 0x2D6, 1);
    write_u8(object_52c + 0x2E0, 0);
    object_52c as u32
}

/// Writes fixed values, starting at `+0xAFC`.
///
/// # Original (untabled)
/// - Address: `0x807C2290` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_afc_807c2290(this: usize) {
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0xAFC, 0);
    write_u8(this + 0x541, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C22B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c22b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2500() {
}
