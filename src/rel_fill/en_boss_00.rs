//! `d_en_bossNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C00340` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c00340(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C00420` (`d_en_bossNP`), 104 bytes.
pub unsafe fn destroy_80c00420(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
        call2(0x802B_E7C0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C00490` (`d_en_bossNP`), 108 bytes.
pub unsafe fn destroy_80c00490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
            call2(0x802B_E7C0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C008E0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c008e0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x8082_F528u32));
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C009E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c009e0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C009F0` (`d_en_bossNP`), 92 bytes.
pub unsafe fn step_through_virtual_80c009f0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    call2(method_2, this as u32, platform::rel(0x80C6_C958u32));
    let object_e84 = read_u32(this + 0xE84) as usize;
    let object_60_2 = read_u32(object_e84 + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method, object_e84 as u32, platform::rel(0x8082_F5F0u32));
    result_2
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C00A50` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_8006d090_80c00a50(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_71F8usize));
    let global_2 = read_f32(platform::rel(0x80C5_721Cusize));
    let global_3 = read_f32(platform::rel(0x80C5_71E0usize));
    let global_4 = read_f32(platform::rel(0x80C5_71DCusize));
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_71A4u32), platform::rel(0x80C5_7198u32), platform::rel(0x80C5_71B0u32), global, global_4, global_3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C00AA0` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_80168400_80c00aa0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let field_b0 = read_f32(this + 0xB0);
    let local_8 = read_f32(stack);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x80C5_71E0usize));
    let global_2 = read_f32(platform::rel(0x80C5_71DCusize));
    write_f32(this + 0x168, fsubs(f64::from(local_c), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(local_8), f64::from(field_ac)));
    write_f32(this + 0x16C, global_2);
    write_f32(this + 0x170, global);
    platform::rel(0x80C5_71BCu32)
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C00DC0` (`d_en_bossNP`), 100 bytes.
pub unsafe fn get_0_80c00dc0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_71E4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C00DD0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn get_0_80c00dd0() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_71D0usize));
    write_u32(stack + 4, fctiwz(global));
    let local_c = read_u32(stack + 4);
    local_c
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C00E00` (`d_en_bossNP`), 36 bytes.
pub unsafe fn get_0_80c00e00() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_71D4usize));
    write_u32(stack + 4, fctiwz(global));
    let local_c = read_u32(stack + 4);
    local_c
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C00E30` (`d_en_bossNP`), 104 bytes.
pub unsafe fn call_80064680_80c00e30(this: usize) -> u32 {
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
    let result = method_call(0x106, this as u32, field_764 | 0x200, stack as u32, 0, 0, field_b0, field_ac);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C00F00` (`d_en_bossNP`), 228 bytes.
pub unsafe fn step_through_virtual_80c00f00(this: usize) -> u32 {
    let field_5f4 = read_u32(this + 0x5F4);
    let chosen: u32;
    if field_5f4 != 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394 + 0x28) as usize;
        let result = call1(method_4, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_2, result, platform::rel(0x80C6_CCD4u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
            chosen_2 = 0;
        } else {
            let field_1ea = u32::from(read_u8(this + 0x1EA));
            let chosen_3: u32;
            if field_1ea == 0 {
                chosen_3 = 0;
            } else {
                let field_794 = read_u32(this + 0x794);
                let chosen_4: u32;
                if field_794 & 2 != 0 {
                    chosen_4 = 0;
                } else {
                    let object_394_2 = read_u32(this + 0x394) as usize;
                    let method = read_u32(object_394_2 + 0x28) as usize;
                    let result_3 = call1(method, (this + 0x394) as u32);
                    let vtable_2 = read_u32(result_3 as usize) as usize;
                    let method_3 = read_u32(vtable_2 + 0x14) as usize;
                    let result_4 = call2(method_3, result_3, 0x8035_85C4);
                    chosen_4 = (((0u32.wrapping_sub(result_4) | result_4) >> 31).leading_zeros()) >> 5;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80C01070` (`d_en_bossNP`), 88 bytes.
pub unsafe fn call_slot_10_80c01070(this: usize) -> u32 {
    let field_eac = u32::from(read_u16(this + 0xEAC));
    if field_eac != 0 {
        write_u16(this + 0xEAC, field_eac.wrapping_sub(1) as u16);
    }
    let field_eae = u32::from(read_u16(this + 0xEAE));
    if field_eae != 0 {
        write_u16(this + 0xEAE, field_eae.wrapping_sub(1) as u16);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_eae);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C010D0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80c01120_80c010d0(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(platform::rel(0x80C0_1120usize), arg3);
    }
    let result_2 = call2(0x800A_8D90, arg3, arg4);
    result_2
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C01260` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_800a8e10_80c01260(arg3: u32) -> u32 {
    call1(0x800A_8E10, arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C01290` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c01290() {
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C012A0` (`d_en_bossNP`), 56 bytes.
pub unsafe fn destroy_80c012a0(this: usize) -> u32 {
    let field_f74 = read_u32(this + 0xF74);
    call1(0x802B_9280, field_f74);
    let result_2 = call1(platform::rel(0x80C1_89D0usize), this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C013C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c013c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C013D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c013d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C014F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c014f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C018C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c018c0() {
}

/// Calls `0x800AC1A0`.
///
/// # Original (untabled)
/// - Address: `0x80C019B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac1a0_80c019b0(arg3: u32) -> u32 {
    let result = call1(0x800A_C1A0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C019C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c019c0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C019D0` (`d_en_bossNP`), 240 bytes.
pub unsafe fn step_through_80c00d50_80c019d0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    if field_6f8 != 0 {
        call1(platform::rel(0x80C0_0EA0usize), this as u32);
    }
    let field_f6c = u32::from(read_u8(this + 0xF6C));
    if field_f6c != 0 {
        let result_4 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        write_u8(this + 0x348, result_4 as u8);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x480) as usize;
    call1(method, this as u32);
    call1(0x800A_A400, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_2 + 0x4C4) as usize;
    let result_7 = call1(method_5, this as u32);
    let result_8 = call2(0x800A_A620, this as u32, result_7 as i16 as u32);
    let chosen: u32;
    if result_8 != 0 {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x4B0) as usize;
        call1(method_4, this as u32);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_4 + 0xD4) as usize;
        let result_10 = call2(method_2, this as u32, 0x8035_82C4);
        chosen = result_10;
    } else {
        chosen = result_8;
    }
    chosen
}

/// Calls `0x800AC310`.
///
/// # Original (untabled)
/// - Address: `0x80C01AC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac310_80c01ac0(arg3: u32) -> u32 {
    let result = call1(0x800A_C310, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C01AD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c01ad0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C01AE0` (`d_en_bossNP`), 212 bytes.
pub unsafe fn step_through_800aa2a0_80c01ae0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    let result_2 = call1(0x800A_A2A0, this as u32);
    write_u32(this + 0x764, result_2);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    if field_6f8 != 0 {
        call1(platform::rel(0x80C0_0EA0usize), this as u32);
    }
    let field_f6c = u32::from(read_u8(this + 0xF6C));
    if field_f6c != 0 {
        let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        write_u8(this + 0x348, result_5 as u8);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x480) as usize;
    call1(method_3, this as u32);
    call1(0x800A_A400, this as u32);
    let result_8 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_8 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let result_9 = call2(method, this as u32, platform::rel(0x80C6_CAD4u32));
        chosen = result_9;
    } else {
        chosen = result_8;
    }
    chosen
}

/// Calls `0x80C197B0`.
///
/// # Original (untabled)
/// - Address: `0x80C01BB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c197b0_80c01bb0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C1_97B0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C01BC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c01bc0() {
}

/// Calls `0x800AC7A0`.
///
/// # Original (untabled)
/// - Address: `0x80C01DE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac7a0_80c01de0(arg3: u32) -> u32 {
    let result = call1(0x800A_C7A0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C01DF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c01df0() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C01E00` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_80c00d50_80c01e00(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    if field_6f8 != 0 {
        call1(platform::rel(0x80C0_0EA0usize), this as u32);
    }
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    let chosen_2: u32;
    if field_770 == 0 {
        chosen = field_770;
        chosen_2 = 0;
    } else {
        let result_4 = call1(0x8016_2D00, field_770);
        chosen = result_4;
        chosen_2 = result_4;
    }
    if chosen_2 == 0 {
        write_u32(this + 0x360, 2);
    }
    let field_360 = read_u32(this + 0x360);
    let chosen_3: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
            let chosen_4: u32;
            if result_5 != 0 {
                let field_798 = read_u32(this + 0x798);
                write_u32(this + 0x798, field_798.wrapping_sub(1));
                let chosen_5: u32;
                if (field_798.wrapping_sub(1) as i32) > 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method = read_u32(object_60 + 0xD4) as usize;
                    let result_6 = call2(method, this as u32, platform::rel(0x80C6_CA94u32));
                    chosen_5 = result_6;
                } else {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                    let result_7 = call2(method_2, this as u32, platform::rel(0x80C6_CB54u32));
                    chosen_5 = result_7;
                }
                chosen_4 = chosen_5;
            } else {
                chosen_4 = result_5;
            }
            return chosen_4;
        }
        chosen_3 = chosen;
    } else {
        call2(0x800A_A6A0, this as u32, chosen_2);
        let result_9 = call1(0x800A_B700, this as u32);
        let chosen_6: u32;
        if result_9 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            write_u8(chosen_2.wrapping_add(0x348) as usize, field_348 as u8);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_3 + 0x4EC) as usize;
            call1(method_4, this as u32);
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_4 + 0x4E8) as usize;
            call1(method_6, this as u32);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_7 = read_u32(object_60_5 + 0x58C) as usize;
            call1(method_7, this as u32);
            write_u32(this + 0x770, 0);
            let object_758 = read_u32(this + 0x758) as usize;
            let field_10 = read_u32(object_758 + 0x10);
            let chosen_7: u32;
            if field_10 != 0 {
                let global = read_f32(platform::rel(0x80C5_71F8usize));
                let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                let result_13 = method_call((this + 0x67C) as u32, 1, global);
                chosen_7 = result_13;
            } else {
                chosen_7 = object_758 as u32;
            }
            write_u32(this + 0x360, 2);
            chosen_6 = chosen_7;
        } else {
            let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
            let result_14 = method_call((this + 0x644) as u32);
            let global_2 = read_f32(platform::rel(0x80C5_7250usize));
            if result_14 <= global_2 {
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_5 = read_u32(object_60_6 + 0x578) as usize;
                let result_15 = call1(method_5, this as u32);
                return result_15;
            }
            chosen_6 = platform::rel(0x80C5_0000u32);
        }
        chosen_3 = chosen_6;
    }
    chosen_3
}

/// Calls `0x800ACA40`.
///
/// # Original (untabled)
/// - Address: `0x80C01FD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800aca40_80c01fd0(arg3: u32) -> u32 {
    let result = call1(0x800A_CA40, arg3);
    result
}

/// Stores 2 fields, starting at `+0xEAC`.
///
/// # Original (untabled)
/// - Address: `0x80C01FE0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn copy_into_eac_80c01fe0(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_eae = u32::from(read_u16(this + 0xEAE));
    write_u32(stack + 0xC, field_eae);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7240usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7240usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x80C5_71CCusize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_3 = read_f32(platform::rel(0x80C5_7238usize));
    let global_4 = read_f32(platform::rel(0x80C5_71C8usize));
    write_u32(stack + 4, fctiwz(global_4));
    let local_c = read_u32(stack + 4);
    write_u16(this + 0xEAC, local_c as u16);
    write_u32(stack + 0x14, fctiwz(fadds(f64::from(fsubs(local_10, global)), f64::from((f64::from(global_2) * f64::from(global_3)) as f32))));
    let local_1c = read_u32(stack + 0x14);
    write_u16(this + 0xEAE, local_1c as u16);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02050` (`d_en_bossNP`), 252 bytes.
pub unsafe fn step_through_80c00d50_80c02050(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    let chosen: u32;
    if field_6f8 != 0 {
        let result_3 = call1(platform::rel(0x80C0_0EA0usize), this as u32);
        chosen = result_3;
    } else {
        chosen = object_e80 as u32;
    }
    let field_780 = read_u32(this + 0x780);
    let chosen_2: u32;
    if field_780 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x4C0) as usize;
        let result_4 = call1(method_3, this as u32);
        if result_4 != 0 {
            return result_4;
        }
        chosen_2 = result_4;
    } else {
        chosen_2 = chosen;
    }
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_3: u32;
            if field_500 == 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_4 = read_u32(object_60_2 + 0xD4) as usize;
                let result_5 = call2(method_4, this as u32, platform::rel(0x80C6_C918u32));
                chosen_3 = result_5;
            } else {
                chosen_3 = chosen_2;
            }
            return chosen_3;
        }
    } else {
        let field_500_2 = u32::from(read_u16(this + 0x500));
        if field_500_2 == 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_3 + 0x4A0) as usize;
            let result_6 = call1(method, this as u32);
            write_u16(this + 0x500, result_6 as u16);
            write_u16(this + 0x792, 0);
            write_u32(this + 0x360, 2);
            return result_6;
        }
    }
    chosen_2
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C02150` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c02150() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C02160` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c02160() -> u32 {
    0
}

/// Calls `0x800ACC20`.
///
/// # Original (untabled)
/// - Address: `0x80C02170` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acc20_80c02170(arg3: u32) -> u32 {
    let result = call1(0x800A_CC20, arg3);
    result
}

/// Calls `0x800ACD60`.
///
/// # Original (untabled)
/// - Address: `0x80C02180` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd60_80c02180(arg3: u32) -> u32 {
    let result = call1(0x800A_CD60, arg3);
    result
}

/// Calls `0x800ACF20`.
///
/// # Original (untabled)
/// - Address: `0x80C02340` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acf20_80c02340(arg3: u32) -> u32 {
    let result = call1(0x800A_CF20, arg3);
    result
}

/// Calls `0x800ACFF0`.
///
/// # Original (untabled)
/// - Address: `0x80C02350` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acff0_80c02350(arg3: u32) -> u32 {
    let result = call1(0x800A_CFF0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02360` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_8006cde0_80c02360(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x53C) as usize;
    call1(method, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7254usize));
    if field_ec <= global {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_CA18u32), field_ec);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394 + 0x1C) as usize;
        call1(method_4, (this + 0x394) as u32);
    }
    let result_6 = call1(platform::rel(0x80C0_0D50usize), this as u32);
    result_6
}

/// Calls `0x800AD090`.
///
/// # Original (untabled)
/// - Address: `0x80C02410` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad090_80c02410(arg3: u32) -> u32 {
    let result = call1(0x800A_D090, arg3);
    result
}

/// Calls `0x800AD150`.
///
/// # Original (untabled)
/// - Address: `0x80C02420` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad150_80c02420(arg3: u32) -> u32 {
    let result = call1(0x800A_D150, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02430` (`d_en_bossNP`), 172 bytes.
pub unsafe fn step_through_8006cde0_80c02430(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7254usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_CA18u32), field_ec);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x1C) as usize;
        call1(method_3, (this + 0x394) as u32);
    }
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    let chosen: u32;
    if field_6f8 != 0 {
        let result_6 = call1(platform::rel(0x80C0_0EA0usize), this as u32);
        chosen = result_6;
    } else {
        chosen = object_e80 as u32;
    }
    chosen
}

/// Calls `0x800AD250`.
///
/// # Original (untabled)
/// - Address: `0x80C024E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad250_80c024e0(arg3: u32) -> u32 {
    let result = call1(0x800A_D250, arg3);
    result
}

/// Calls `0x800AD310`.
///
/// # Original (untabled)
/// - Address: `0x80C024F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad310_80c024f0(arg3: u32) -> u32 {
    let result = call1(0x800A_D310, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02500` (`d_en_bossNP`), 172 bytes.
pub unsafe fn step_through_8006cde0_80c02500(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7254usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_CA18u32), field_ec);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x1C) as usize;
        call1(method_3, (this + 0x394) as u32);
    }
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let object_e80 = read_u32(this + 0xE80) as usize;
    let field_6f8 = u32::from(read_u8(object_e80 + 0x6F8));
    let chosen: u32;
    if field_6f8 != 0 {
        let result_6 = call1(platform::rel(0x80C0_0EA0usize), this as u32);
        chosen = result_6;
    } else {
        chosen = object_e80 as u32;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C025B0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_80c19f50_80c025b0(this: usize) -> u32 {
    call1(platform::rel(0x80C1_9F50usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_725Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7258usize));
    write_f32(this + 0xB4, global_2);
    let field_e84 = read_u32(this + 0xE84);
    write_f32(this + 0x114, global);
    let method_call = platform::guest_fn!(platform::rel(0x8070_C260usize), fn(u32, f32) -> u32);
    let result_2 = method_call(field_e84, global_2);
    write_u32(this + 0x360, 1);
    result_2
}

/// Calls `0x80C1A040`.
///
/// # Original (untabled)
/// - Address: `0x80C02610` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c1a040_80c02610(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C1_A040usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02840` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02840() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02A40` (`d_en_bossNP`), 224 bytes.
pub unsafe fn step_through_8023a0b0_80c02a40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_94ECu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_71F8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_722Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_71F8usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_5 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x520) as usize;
    let result_6 = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(this + 0x794, 1);
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_6)) as u16);
    let result_7 = call2(0x8008_C380, (this + 0x148) as u32, 0x8042_C1A0);
    write_u32(this + 0x360, 1);
    result_7
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02B60` (`d_en_bossNP`), 348 bytes.
pub unsafe fn step_through_80c00d50_80c02b60(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let result_3 = call2(0x8016_2D50, 0x1E, 0);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let chosen_2: u32;
            if result_3 != 0 {
                let result_4 = call2(0x8016_2D50, 0x1E, 0);
                let chosen_3: u32;
                if result_4 != 0 {
                    let method_call = platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32);
                    let result_5 = method_call(result_4);
                    write_u32(stack + 4, 0xBFu32 ^ 0x8000_0000);
                    write_u32(stack, 0x4330_0000);
                    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7248usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7248usize) + 4)));
                    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                    write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global)) * f64::from(result_5)) as f32));
                    let local_14 = read_u32(stack + 0xC);
                    let method_call = platform::guest_fn!(platform::rel(0x806A_BC10usize), fn(u32, f32, f32) -> u32);
                    let result_6 = method_call(result_4, result_5, global as f32);
                    let chosen_4: u32;
                    if result_6 != 0 {
                        chosen_4 = 0xBF;
                    } else {
                        chosen_4 = local_14;
                    }
                    let object_e84 = read_u32(this + 0xE84) as usize;
                    write_u8(object_e84 + 0x61C, chosen_4 as u8);
                    let result_7 = call2(0x800B_95B0, (object_e84 + 0x674) as u32, chosen_4 & 0xFF);
                    chosen_3 = result_7;
                } else {
                    chosen_3 = result_4;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result_3;
            }
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_5: u32;
            if field_500 == 0 {
                let result_8 = call1(platform::rel(0x80C0_12E0usize), this as u32);
                chosen_5 = result_8;
            } else {
                chosen_5 = chosen_2;
            }
            return chosen_5;
        }
        chosen = result_3;
    } else {
        let chosen_6: u32;
        if result_3 != 0 {
            let object_394 = read_u32(result_3.wrapping_add(0x394) as usize) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_9 = call1(method, result_3.wrapping_add(0x394));
            let vtable = read_u32(result_9 as usize) as usize;
            let method_2 = read_u32(vtable + 0x14) as usize;
            let result_10 = call2(method_2, result_9, platform::rel(0x8082_BD84u32));
            if (0u32.wrapping_sub(result_10) | result_10) >> 31 != 0 {
                let field_360_2 = read_u32(this + 0x360);
                write_u16(this + 0x500, 0x6E);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
            chosen_6 = result_10;
        } else {
            chosen_6 = result_3;
        }
        chosen = chosen_6;
    }
    chosen
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C02CC0` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_slot_d4_80c02cc0(this: usize) -> u32 {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 8);
    let object_e84 = read_u32(this + 0xE84) as usize;
    let object_60 = read_u32(object_e84 + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, object_e84 as u32, platform::rel(0x8082_F6F0u32));
    result
}

/// Calls `0x800AE660`.
///
/// # Original (untabled)
/// - Address: `0x80C02CF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae660_80c02cf0(arg3: u32) -> u32 {
    let result = call1(0x800A_E660, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02D00` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_80c00d50_80c02d00(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    call1(platform::rel(0x80C0_12E0usize), this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x4A8, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0xD4) as usize;
    let result_5 = call2(method_3, this as u32, platform::rel(0x80C6_CD58u32));
    result_5
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80C02D90` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_360_80c02d90(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Calls `0x800B95B0`.
///
/// # Original (untabled)
/// - Address: `0x80C02DA0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_800b95b0_80c02da0(this: usize) -> u32 {
    let object_e84 = read_u32(this + 0xE84) as usize;
    write_u8(object_e84 + 0x61C, 0);
    let result = call2(0x800B_95B0, (object_e84 + 0x674) as u32, 0);
    result
}

/// Returns 8.
///
/// # Original (untabled)
/// - Address: `0x80C02EC0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_8_80c02ec0() -> u32 {
    8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02ED0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02ed0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02EE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02ee0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C02EF0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c02ef0() -> u32 {
    1
}

/// Returns the address of the member at `+0x38D`.
///
/// # Original (untabled)
/// - Address: `0x80C02F00` (`d_en_bossNP`), 8 bytes.
pub unsafe fn member_at_38d_80c02f00(arg3: u32) -> u32 {
    arg3.wrapping_add(0x38D)
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C02F10` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c02f10() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C02F20` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c02f20() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02F30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02f30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02F40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02f40() {
}

/// Calls `0x8009EA50`.
///
/// # Original (untabled)
/// - Address: `0x80C02F50` (`d_en_bossNP`), 8 bytes.
pub unsafe fn forward_to_8009ea50_80c02f50(arg3: u32) -> u32 {
    let result = call1(0x8009_EA50, arg3.wrapping_add(0x464));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C02F60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c02f60() {
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C02F70` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c02f70(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51A, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C02F90` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c02f90(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x519, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C02FB0` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c02fb0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x518, field_5f0, 0);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C02FD0` (`d_en_bossNP`), 136 bytes.
pub unsafe fn step_through_virtual_80c02fd0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0x18) as usize;
    let result = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method_2 = read_u32(object_544 + 0x30) as usize;
        let result_2 = call4(method_2, (this + 0x544) as u32, 0x517, field_5f0, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
        let method = read_u32(object_544_2 + 0x30) as usize;
        let result_3 = call4(method, (this + 0x544) as u32, 0x516, field_5f0_2, 0);
        chosen = result_3;
    }
    chosen
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C03060` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c03060() -> u32 {
    0
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03070` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03070(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51C, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03090` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03090(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51B, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C030B0` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c030b0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x51A, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C030D0` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c030d0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x519, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C030F0` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c030f0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x514, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03110` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03110(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x513, field_5f0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03130() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03140() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C03150` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c03150() -> u32 {
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C03160` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c03160() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C03170` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c03170() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03180` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03180() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03190` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03190() {
}

/// Calls the virtual method in slot `+0x2F8`.
///
/// # Original (untabled)
/// - Address: `0x80C031A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_2f8_80c031a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F8) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C031B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c031b0() {
}

/// Calls the virtual method in slot `+0x2F4`.
///
/// # Original (untabled)
/// - Address: `0x80C031C0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_2f4_80c031c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F4) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C031D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c031d0() {
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x80C031E0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_40_80c031e0() -> u32 {
    0x28
}

/// Calls `0x802B9210`.
///
/// # Original (untabled)
/// - Address: `0x80C031F0` (`d_en_bossNP`), 92 bytes.
pub unsafe fn call_802b9210_80c031f0(this: usize) -> u32 {
    let field_5f8 = read_u32(this + 0x5F8);
    let chosen: u32;
    if field_5f8 == 0 {
        let result = call1(0x802B_9210, 8);
        if result != 0 {
            write_u32(result.wrapping_add(4) as usize, 0x12);
            write_u32(result as usize, platform::rel(0x80C5_9BA8u32));
        }
        write_u32(this + 0x5F8, result);
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C03250` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c03250(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C03290` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c03290() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C032A0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c032a0() -> u32 {
    0
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80C032B0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80c032b0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C032E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c032e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C032F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c032f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03300` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03300() {
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03310` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03310(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x50C, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03330` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03330(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x50B, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03350` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03350(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x50D, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03370` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03370(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x508, field_5f0, 0);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C03390` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c03390(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x506, field_5f0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C033B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c033b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C033C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c033c0() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C033D0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c033d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7250usize));
    global
}

/// Calls `0x801662F0`.
///
/// # Original (untabled)
/// - Address: `0x80C033E0` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_801662f0_80c033e0(this: usize) -> u32 {
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C5_71F8usize));
    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x67C) as u32, 0, global);
    result
}

/// Calls `0x80166280`.
///
/// # Original (untabled)
/// - Address: `0x80C03410` (`d_en_bossNP`), 12 bytes.
pub unsafe fn forward_to_80166280_80c03410(arg3: u32) -> u32 {
    let result = call2(0x8016_6280, arg3.wrapping_add(0x67C), 0);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C03420` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c03420() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03430` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03430() {
}

/// Reads the field at `+0x794`.
///
/// # Original (untabled)
/// - Address: `0x80C03440` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_794_80c03440(this: usize) -> u32 {
    let field_794 = read_u32(this + 0x794);
    field_794 & 2
}

/// Reads the field at `+0x794`.
///
/// # Original (untabled)
/// - Address: `0x80C03450` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_794_80c03450(this: usize) -> u32 {
    let field_794 = read_u32(this + 0x794);
    field_794 & 2
}

/// Reads the field at `+0x794`.
///
/// # Original (untabled)
/// - Address: `0x80C03460` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_794_80c03460(this: usize) -> u32 {
    let field_794 = read_u32(this + 0x794);
    field_794 & 2
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C03470` (`d_en_bossNP`), 32 bytes.
pub unsafe fn copy_into_0_80c03470(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C5_71F8usize));
    let global_2 = read_f32(platform::rel(0x80C5_726Cusize));
    write_f32(this, global);
    write_f32(this + 4, global);
    write_f32(this + 8, global_2);
    global
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C03490` (`d_en_bossNP`), 20 bytes.
pub unsafe fn copy_into_0_80c03490(this: usize, arg4: usize) -> f32 {
    let field_788 = read_f32(arg4 + 0x788);
    let field_784 = read_f32(arg4 + 0x784);
    write_f32(this, field_784);
    write_f32(this + 4, field_788);
    field_788
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C034B0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c034b0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_71FCusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C034C0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c034c0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7270usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C034D0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c034d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_722Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C034E0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c034e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_722Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C034F0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c034f0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7274usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C03500` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c03500() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7250usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C03510` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c03510() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7224usize));
    global
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C03520` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c03520(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x4A5, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03540` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03540() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C03550` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_8016d4b0_80c03550(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xF78) as u32) != 0 {
            if ((this + 0xF78) as u32) != 0 {
                write_u32(this + 0xF78, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0xF78) as u32, 0x8032_9958);
                if ((this + 0xF78) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0xF78) as u32, 0);
                }
            }
        }
        call2(0x800E_8160, (this + 0xF5C) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0xECC) as u32, platform::rel(0x80C0_0550u32), 0x18, 6);
        if ((this + 0xEB0) as u32) != 0 {
            if ((this + 0xEB0) as u32) != 0 {
                call2(0x802B_E7C0, (this + 0xEBC) as u32, 0xFFFF_FFFF);
                call2(0x802B_E7C0, (this + 0xEB0) as u32, 0);
            }
        }
        if (this as u32) != 0 {
            call2(0x800A_8B10, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03640` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03640() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03650` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03650() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03660` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03660() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03670` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03670() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03680` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03680() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C03690` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c03690() -> u32 {
    6
}

/// Returns 6.
///
/// # Original (untabled)
/// - Address: `0x80C036A0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_6_80c036a0() -> u32 {
    6
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C036B0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c036b0() -> u32 {
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C037D0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c037d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03810` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03820` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03820() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03830` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C03840` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c03840() {
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C03850` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c03850(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let (member, receiver) =
        ptmf_scall_target(field_4 as usize, Descriptor::new(this + 8));
    let result = call2(member, receiver as u32, this as u32);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C04850` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c04930_80c04850(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C0_4930usize), field_30);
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
/// - Address: `0x80C04AA0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c04aa0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C04BD0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c04bd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C04C70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c04c70() {
}

/// Calls `0x80C35140`.
///
/// # Original (untabled)
/// - Address: `0x80C04FF0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_80c35140_80c04ff0(arg3: u32) -> u32 {
    call1(platform::rel(0x80C3_5140usize), arg3);
    1
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C05020` (`d_en_bossNP`), 44 bytes.
pub unsafe fn forward_to_800a8e10_80c05020(arg3: u32) -> u32 {
    let result = call1(0x800A_8E10, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80C05050` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80c05050(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C05060` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8008c330_80c05060(this: usize) -> u32 {
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0x380, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    write_f32(this + 0x114, result_2);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    let result_3 = call2(method, this as u32, 0x8035_81C4);
    result_3
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80C052E0` (`d_en_bossNP`), 80 bytes.
pub unsafe fn call_slot_a0_80c052e0(this: usize) -> u32 {
    let object_af0 = read_u32(this + 0xAF0) as usize;
    let field_4 = read_u32(object_af0 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x10E8, field_ac);
    write_f32(this + 0x10EC, field_b0);
    write_f32(this + 0x10F0, field_b4);
    let object_ec0 = read_u32(this + 0xEC0) as usize;
    let field_4_2 = read_u32(object_af0 + 4);
    let method = read_u32(object_ec0 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0xEC0) as u32, field_4_2, 0, (this + 0x10E8) as u32, 0, 0, field_b0, field_ac);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80C05330` (`d_en_bossNP`), 80 bytes.
pub unsafe fn call_slot_a0_80c05330(this: usize) -> u32 {
    let object_af0 = read_u32(this + 0xAF0) as usize;
    let field_4 = read_u32(object_af0 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x10F4, field_ac);
    write_f32(this + 0x10F8, field_b0);
    write_f32(this + 0x10FC, field_b4);
    let object_fd4 = read_u32(this + 0xFD4) as usize;
    let field_4_2 = read_u32(object_af0 + 4);
    let method = read_u32(object_fd4 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0xFD4) as u32, field_4_2, 0, (this + 0x10F4) as u32, 0, 0, field_b0, field_ac);
    result
}

/// Calls `0x800AE500`.
///
/// # Original (untabled)
/// - Address: `0x80C05460` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae500_80c05460(arg3: u32) -> u32 {
    let result = call1(0x800A_E500, arg3);
    result
}

/// Stores 4 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05470` (`d_en_bossNP`), 44 bytes.
pub unsafe fn copy_into_0_80c05470(this: usize) {
    write_u32(platform::rel(0x8082_F8CCusize), 1);
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x380, 3);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0xEBC, 0);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C054A0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c054a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_CE14u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C054C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c054c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C054D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c054d0() {
}

/// Calls `0x800AE510`.
///
/// # Original (untabled)
/// - Address: `0x80C054E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae510_80c054e0(arg3: u32) -> u32 {
    let result = call1(0x800A_E510, arg3);
    result
}

/// Calls `0x800AE500`.
///
/// # Original (untabled)
/// - Address: `0x80C054F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae500_80c054f0(arg3: u32) -> u32 {
    let result = call1(0x800A_E500, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C05500` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_800ab9f0_80c05500(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_B9F0, this as u32);
    let result_2 = call1(platform::rel(0x80C0_5200usize), this as u32);
    write_u32(this + 0xEAC, result_2);
    let field_e98 = read_u32((((this as u32).wrapping_add(result_2 << 2)).wrapping_add(0xE98)) as usize);
    call2(0x8006_CED0, stack as u32, field_e98);
    let local_8 = read_f32(stack);
    let field_ac = read_f32(this + 0xAC);
    let field_eac = read_u32(this + 0xEAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_50D0usize), fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, field_eac, local_8);
    write_u32(stack + 0x14, result_4 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_72F0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_72F0usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(this + 0xEBC, 0xFFFF_FFFF);
    write_f32(this + 0xE8, (f64::from(fsubs(f64::from(local_8), f64::from(field_ac))) / f64::from(fsubs(local_18, global))) as f32);
    0x4330_0000
}

/// Calls `0x800ABB90`.
///
/// # Original (untabled)
/// - Address: `0x80C055B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb90_80c055b0(arg3: u32) -> u32 {
    let result = call1(0x800A_BB90, arg3);
    result
}

/// Calls `0x800ABB80`.
///
/// # Original (untabled)
/// - Address: `0x80C055C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb80_80c055c0(arg3: u32) -> u32 {
    let result = call1(0x800A_BB80, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C055D0` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_800abdb0_80c055d0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_BDB0, this as u32);
    let result_2 = call1(platform::rel(0x80C0_5200usize), this as u32);
    write_u32(this + 0xEAC, result_2);
    let field_e98 = read_u32((((this as u32).wrapping_add(result_2 << 2)).wrapping_add(0xE98)) as usize);
    call2(0x8006_CED0, stack as u32, field_e98);
    let local_8 = read_f32(stack);
    let field_ac = read_f32(this + 0xAC);
    let field_eac = read_u32(this + 0xEAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_50D0usize), fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, field_eac, local_8);
    write_u32(stack + 0x14, result_4 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_72F0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_72F0usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(this + 0xEBC, 0xFFFF_FFFF);
    write_f32(this + 0xE8, (f64::from(fsubs(f64::from(local_8), f64::from(field_ac))) / f64::from(fsubs(local_18, global))) as f32);
    0x4330_0000
}

/// Calls `0x800ABF30`.
///
/// # Original (untabled)
/// - Address: `0x80C05680` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf30_80c05680(arg3: u32) -> u32 {
    let result = call1(0x800A_BF30, arg3);
    result
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C05690` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c05690(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Calls `0x80C051B0`.
///
/// # Original (untabled)
/// - Address: `0x80C056A0` (`d_en_bossNP`), 196 bytes.
pub unsafe fn call_80c051b0_80c056a0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(platform::rel(0x80C0_51B0usize), stack as u32, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let local_8 = read_f32(stack);
    let chosen: u32;
    if field_ac >= local_8 {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let field_7fbd3e60 = u32::from(read_u8(chosen.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x80C5_730Cusize));
    write_u32(stack + 0x10, 0x4330_0000);
    let field_120 = read_u32(this + 0x120);
    write_u32(stack + 0x14, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_72F0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_72F0usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u8(this + 0x348, chosen as u8);
    write_f32(this + 0x11C, global);
    let global_3 = read_f32(platform::rel(0x80C5_A244usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0xF4, (f64::from(fsubs(local_18, global_2)) * f64::from(global_3)) as f32);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    let global_4 = read_u32(platform::rel(0x80C5_A248usize));
    write_u16(this + 0x500, global_4 as u16);
    platform::rel(0x80C5_A244u32)
}

/// Calls the virtual method in slot `+0x34`.
///
/// # Original (untabled)
/// - Address: `0x80C05A10` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_34_80c05a10(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x34) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x50F, field_5f0, 0);
    result
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C05A30` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c05a30(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Stores 2 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x80C05A40` (`d_en_bossNP`), 24 bytes.
pub unsafe fn copy_into_104_80c05a40(this: usize) {
    let global = read_f32(platform::rel(0x80C5_72D8usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0x11C, global);
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C05A60` (`d_en_bossNP`), 592 bytes.
pub unsafe fn step_through_8006cde0_80c05a60(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CDE0, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_ec = read_f32(this + 0xEC);
    let field_eac = read_u32(this + 0xEAC);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_ec)));
    let field_e98 = read_u32((((this as u32).wrapping_add(field_eac << 2)).wrapping_add(0xE98)) as usize);
    let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, f32) -> u32);
    method_call((stack + 4) as u32, field_e98, field_b0);
    let local_c = read_f32(stack + 4);
    write_f32(stack, local_c);
    let global = read_f32(platform::rel(0x80C5_A250usize));
    let method_call = platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(u32, u32, f32) -> f32);
    let result_3 = method_call((this + 0xAC) as u32, stack as u32, global);
    write_f32(this + 0xAC, result_3);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_72D8usize));
        write_f32(this + 0xEC, global_2);
    }
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u32(stack + 0x14, field_ac0 ^ 0x8000_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_72F0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_72F0usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x80C5_A254usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0x1C, fctiwz(fadds(f64::from(fsubs(local_18, global_3)), f64::from(global_4))));
    let local_24 = read_u32(stack + 0x1C);
    write_u16(this + 0xAC0, local_24 as u16);
    let global_5 = read_f32(platform::rel(0x80C5_A258usize));
    write_u32(stack + 0x24, fctiwz(global_5));
    let local_2c = read_u32(stack + 0x24);
    if ((local_24 as i16 as u32) as i32) < ((local_2c as i16 as u32) as i32) {
        write_u16(this + 0xAC0, local_2c as u16);
    }
    let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, field_ac0_2.wrapping_add(field_102) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x544) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_ac0_2, fsubs(local_18, global_3), global_3 as f32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x548) as usize;
    call1(method_3, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x570) as usize;
    call1(method_4, this as u32);
    let local_8 = read_f32(stack);
    let field_ac = read_f32(this + 0xAC);
    let global_6 = read_f32(platform::rel(0x80C5_A25Cusize));
    let chosen: u32;
    if (fsubs(f64::from(local_8), f64::from(field_ac))).abs() <= global_6 {
        let global_7 = read_f32(platform::rel(0x80C5_72D8usize));
        write_f32(this + 0xE8, global_7);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32, f32) -> u32);
        let result_8 = method_call(this as u32, (this + 0xAC) as u32, (fsubs(f64::from(local_8), f64::from(field_ac))).abs(), local_8);
        write_u8(this + 0x348, result_8 as u8);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_4 + 0x520) as usize;
        let result_9 = call1(method_6, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_ac0_3 = read_u16(this + 0xAC0) as i16 as u32;
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let chosen_2: u32;
        if (field_102_2 as i32) < (0x7FFFu32.wrapping_sub(field_ac0_3) as i32) {
            if (field_102_2 as i32) > ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as i32) {
                return (field_7fbd3e60 as i8 as u32).wrapping_mul(result_9);
            }
            if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as i32) > (field_ac0_3.wrapping_add(field_102_2) as i32) {
                return (field_7fbd3e60 as i8 as u32).wrapping_mul(result_9);
            }
            write_u16(this + 0x102, (((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as u16);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_5 + 0xD4) as usize;
            let result_10 = call4(method_5, this as u32, 0x8035_85C4, field_102_2, field_ac0_3);
            chosen_2 = result_10;
        } else {
            if (field_102_2 as i32) > ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as i32) {
                if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as i32) < (0x8000u32 as i32) {
                    return 0x0001_0000;
                }
                if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as i32) > (field_ac0_3.wrapping_add(field_102_2) as i32) {
                    return 0x0001_0000;
                }
            }
            write_u16(this + 0x102, (((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as i16 as u32) as u16);
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_6 + 0xD4) as usize;
            let result_11 = call4(method, this as u32, 0x8035_85C4, field_102_2, field_ac0_3);
            chosen_2 = result_11;
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80C5_A244u32);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C05D00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c05d00() {
}

/// Calls `0x80C35C90`.
///
/// # Original (untabled)
/// - Address: `0x80C05D10` (`d_en_bossNP`), 112 bytes.
pub unsafe fn call_80c35c90_80c05d10(this: usize) -> u32 {
    call1(platform::rel(0x80C3_5C90usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_7314usize));
    write_f32(this + 0xB4, global);
    let global_2 = read_f32(platform::rel(0x80C5_A270usize));
    write_f32(this + 0xF8, global_2);
    write_u32(platform::rel(0x8082_F8CCusize), 3);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    write_u32(object_18 + 0x3D4, 1);
    write_u32(object_18 + 0x45C, 1);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C05EB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c05eb0() {
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80C05EC0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_28_80c05ec0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x521, 0);
    result
}

/// Calls `0x801690E0`.
///
/// # Original (untabled)
/// - Address: `0x80C05EE0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_801690e0_80c05ee0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7320usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x644), global);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05EF0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05ef0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7324usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05F00` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05f00() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7310usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05F10` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05f10() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7310usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05F20` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05f20() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7328usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05F30` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05f30() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7318usize));
    global
}

/// Calls the virtual method in slot `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x80C05F40` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_slot_4a4_80c05f40(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4A4) as usize;
    let result = call1(method, this as u32);
    ((result as i16 as u32) as i32 >> 1) as u32
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C05F80` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c05f80() -> u32 {
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05F90` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05f90() -> f32 {
    let global = read_f32(platform::rel(0x80C5_732Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C05FA0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c05fa0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7330usize));
    global
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C05FB0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c05fb0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x44F, 0);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C05FD0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_802dca98_80c05fd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x10E8), platform::rel(0x80C0_0200u32), 0xC, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0xEC0), platform::rel(0x80C0_4CC0u32), 0x114, 2);
        if arg3 != 0 {
            call2(0x800A_8B10, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 24 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C06070` (`d_en_bossNP`), 1772 bytes.
pub unsafe fn step_through_80c06890_80c06070() -> u32 {
    // The original's frame of 0x160 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 86]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C5_AA08usize));
    let global_2 = read_u32(platform::rel(0x80C5_AA0Cusize));
    let global_3 = read_u32(platform::rel(0x80C5_AA10usize));
    let global_4 = read_u32(platform::rel(0x80C5_AA14usize));
    let global_5 = read_u32(platform::rel(0x80C5_AA18usize));
    let global_6 = read_u32(platform::rel(0x80C5_AA1Cusize));
    let global_7 = read_u32(platform::rel(0x80C5_AA20usize));
    let global_8 = read_u32(platform::rel(0x80C5_AA24usize));
    let global_9 = read_u32(platform::rel(0x80C5_AA28usize));
    write_u32(stack + 0x108, global);
    write_u32(stack + 0x10C, global_2);
    write_u32(stack + 0x110, global_3);
    write_u32(stack + 0x114, global_4);
    write_u32(stack + 0x118, global_5);
    write_u32(stack + 0x11C, global_6);
    write_u32(stack + 0x120, global_7);
    write_u32(stack + 0x124, global_8);
    write_u32(stack + 0x128, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6890usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80C5_AA20u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80C6_CD94u32), platform::rel(0x80C5_AB28u32));
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    write_u32(platform::rel(0x80C6_CDA0usize), local_128);
    write_u32(platform::rel(0x80C6_CDA4usize), local_12c);
    write_u32(platform::rel(0x80C6_CDA8usize), local_130);
    write_u32(platform::rel(0x80C6_CDACusize), local_11c);
    write_u32(platform::rel(0x80C6_CDB0usize), local_120);
    write_u32(platform::rel(0x80C6_CDB4usize), local_124);
    write_u32(platform::rel(0x80C6_CDB8usize), local_110);
    write_u32(platform::rel(0x80C6_CDBCusize), local_114);
    write_u32(platform::rel(0x80C6_CDC0usize), local_118);
    write_u32(platform::rel(0x80C6_CD94usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CDC4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CD94u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CD88u32), local_114, local_110, local_124, local_120, local_11c);
    let global_10 = read_u32(platform::rel(0x80C5_AA2Cusize));
    let global_11 = read_u32(platform::rel(0x80C5_AA30usize));
    let global_12 = read_u32(platform::rel(0x80C5_AA34usize));
    let global_13 = read_u32(platform::rel(0x80C5_AA38usize));
    let global_14 = read_u32(platform::rel(0x80C5_AA3Cusize));
    let global_15 = read_u32(platform::rel(0x80C5_AA40usize));
    let global_16 = read_u32(platform::rel(0x80C5_AA44usize));
    let global_17 = read_u32(platform::rel(0x80C5_AA48usize));
    let global_18 = read_u32(platform::rel(0x80C5_AA4Cusize));
    write_u32(stack + 0xE4, global_10);
    write_u32(stack + 0xE8, global_11);
    write_u32(stack + 0xEC, global_12);
    write_u32(stack + 0xF0, global_13);
    write_u32(stack + 0xF4, global_14);
    write_u32(stack + 0xF8, global_15);
    write_u32(stack + 0xFC, global_16);
    write_u32(stack + 0x100, global_17);
    write_u32(stack + 0x104, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6880usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80C5_AA44u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_CDD4u32), platform::rel(0x80C5_AB50u32));
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    write_u32(platform::rel(0x80C6_CDE0usize), local_104);
    write_u32(platform::rel(0x80C6_CDE4usize), local_108);
    write_u32(platform::rel(0x80C6_CDE8usize), local_10c);
    write_u32(platform::rel(0x80C6_CDECusize), local_f8);
    write_u32(platform::rel(0x80C6_CDF0usize), local_fc);
    write_u32(platform::rel(0x80C6_CDF4usize), local_100);
    write_u32(platform::rel(0x80C6_CDF8usize), local_ec);
    write_u32(platform::rel(0x80C6_CDFCusize), local_f0);
    write_u32(platform::rel(0x80C6_CE00usize), local_f4);
    write_u32(platform::rel(0x80C6_CDD4usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CE04usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CDD4u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CDC8u32), local_f0, local_ec, local_100, local_fc, local_f8);
    let global_19 = read_u32(platform::rel(0x80C5_AA50usize));
    let global_20 = read_u32(platform::rel(0x80C5_AA54usize));
    let global_21 = read_u32(platform::rel(0x80C5_AA58usize));
    let global_22 = read_u32(platform::rel(0x80C5_AA5Cusize));
    let global_23 = read_u32(platform::rel(0x80C5_AA60usize));
    let global_24 = read_u32(platform::rel(0x80C5_AA64usize));
    let global_25 = read_u32(platform::rel(0x80C5_AA68usize));
    let global_26 = read_u32(platform::rel(0x80C5_AA6Cusize));
    let global_27 = read_u32(platform::rel(0x80C5_AA70usize));
    write_u32(stack + 0xC0, global_19);
    write_u32(stack + 0xC4, global_20);
    write_u32(stack + 0xC8, global_21);
    write_u32(stack + 0xCC, global_22);
    write_u32(stack + 0xD0, global_23);
    write_u32(stack + 0xD4, global_24);
    write_u32(stack + 0xD8, global_25);
    write_u32(stack + 0xDC, global_26);
    write_u32(stack + 0xE0, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6870usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80C5_AA68u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80C6_CE14u32), platform::rel(0x80C5_AB7Cu32));
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    write_u32(platform::rel(0x80C6_CE20usize), local_e0);
    write_u32(platform::rel(0x80C6_CE24usize), local_e4);
    write_u32(platform::rel(0x80C6_CE28usize), local_e8);
    write_u32(platform::rel(0x80C6_CE2Cusize), local_d4);
    write_u32(platform::rel(0x80C6_CE30usize), local_d8);
    write_u32(platform::rel(0x80C6_CE34usize), local_dc);
    write_u32(platform::rel(0x80C6_CE38usize), local_c8);
    write_u32(platform::rel(0x80C6_CE3Cusize), local_cc);
    write_u32(platform::rel(0x80C6_CE40usize), local_d0);
    write_u32(platform::rel(0x80C6_CE14usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CE44usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CE14u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CE08u32), local_cc, local_c8, local_dc, local_d8, local_d4);
    let global_28 = read_u32(platform::rel(0x80C5_AA74usize));
    let global_29 = read_u32(platform::rel(0x80C5_AA78usize));
    let global_30 = read_u32(platform::rel(0x80C5_AA7Cusize));
    let global_31 = read_u32(platform::rel(0x80C5_AA80usize));
    let global_32 = read_u32(platform::rel(0x80C5_AA84usize));
    let global_33 = read_u32(platform::rel(0x80C5_AA88usize));
    let global_34 = read_u32(platform::rel(0x80C5_AA8Cusize));
    let global_35 = read_u32(platform::rel(0x80C5_AA90usize));
    let global_36 = read_u32(platform::rel(0x80C5_AA94usize));
    write_u32(stack + 0x9C, global_28);
    write_u32(stack + 0xA0, global_29);
    write_u32(stack + 0xA4, global_30);
    write_u32(stack + 0xA8, global_31);
    write_u32(stack + 0xAC, global_32);
    write_u32(stack + 0xB0, global_33);
    write_u32(stack + 0xB4, global_34);
    write_u32(stack + 0xB8, global_35);
    write_u32(stack + 0xBC, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6860usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80C5_AA8Cu32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_CE54u32), platform::rel(0x80C5_ABACu32));
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    write_u32(platform::rel(0x80C6_CE60usize), local_bc);
    write_u32(platform::rel(0x80C6_CE64usize), local_c0);
    write_u32(platform::rel(0x80C6_CE68usize), local_c4);
    write_u32(platform::rel(0x80C6_CE6Cusize), local_b0);
    write_u32(platform::rel(0x80C6_CE70usize), local_b4);
    write_u32(platform::rel(0x80C6_CE74usize), local_b8);
    write_u32(platform::rel(0x80C6_CE78usize), local_a4);
    write_u32(platform::rel(0x80C6_CE7Cusize), local_a8);
    write_u32(platform::rel(0x80C6_CE80usize), local_ac);
    write_u32(platform::rel(0x80C6_CE54usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CE84usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CE54u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CE48u32), local_a8, local_a4, local_b8, local_b4, local_b0);
    let global_37 = read_u32(platform::rel(0x80C5_AA98usize));
    let global_38 = read_u32(platform::rel(0x80C5_AA9Cusize));
    let global_39 = read_u32(platform::rel(0x80C5_AAA0usize));
    let global_40 = read_u32(platform::rel(0x80C5_AAA4usize));
    let global_41 = read_u32(platform::rel(0x80C5_AAA8usize));
    let global_42 = read_u32(platform::rel(0x80C5_AAACusize));
    let global_43 = read_u32(platform::rel(0x80C5_AAB0usize));
    let global_44 = read_u32(platform::rel(0x80C5_AAB4usize));
    let global_45 = read_u32(platform::rel(0x80C5_AAB8usize));
    write_u32(stack + 0x78, global_37);
    write_u32(stack + 0x7C, global_38);
    write_u32(stack + 0x80, global_39);
    write_u32(stack + 0x84, global_40);
    write_u32(stack + 0x88, global_41);
    write_u32(stack + 0x8C, global_42);
    write_u32(stack + 0x90, global_43);
    write_u32(stack + 0x94, global_44);
    write_u32(stack + 0x98, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6850usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80C5_AAB0u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80C6_CE94u32), platform::rel(0x80C5_ABD0u32));
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    write_u32(platform::rel(0x80C6_CEA0usize), local_98);
    write_u32(platform::rel(0x80C6_CEA4usize), local_9c);
    write_u32(platform::rel(0x80C6_CEA8usize), local_a0);
    write_u32(platform::rel(0x80C6_CEACusize), local_8c);
    write_u32(platform::rel(0x80C6_CEB0usize), local_90);
    write_u32(platform::rel(0x80C6_CEB4usize), local_94);
    write_u32(platform::rel(0x80C6_CEB8usize), local_80);
    write_u32(platform::rel(0x80C6_CEBCusize), local_84);
    write_u32(platform::rel(0x80C6_CEC0usize), local_88);
    write_u32(platform::rel(0x80C6_CE94usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CEC4usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CE94u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CE88u32), local_84, local_80, local_94, local_90, local_8c);
    let global_46 = read_u32(platform::rel(0x80C5_AABCusize));
    let global_47 = read_u32(platform::rel(0x80C5_AAC0usize));
    let global_48 = read_u32(platform::rel(0x80C5_AAC4usize));
    let global_49 = read_u32(platform::rel(0x80C5_AAC8usize));
    let global_50 = read_u32(platform::rel(0x80C5_AACCusize));
    let global_51 = read_u32(platform::rel(0x80C5_AAD0usize));
    let global_52 = read_u32(platform::rel(0x80C5_AAD4usize));
    let global_53 = read_u32(platform::rel(0x80C5_AAD8usize));
    let global_54 = read_u32(platform::rel(0x80C5_AADCusize));
    write_u32(stack + 0x54, global_46);
    write_u32(stack + 0x58, global_47);
    write_u32(stack + 0x5C, global_48);
    write_u32(stack + 0x60, global_49);
    write_u32(stack + 0x64, global_50);
    write_u32(stack + 0x68, global_51);
    write_u32(stack + 0x6C, global_52);
    write_u32(stack + 0x70, global_53);
    write_u32(stack + 0x74, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6840usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80C5_AAD4u32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80C6_CED4u32), platform::rel(0x80C5_ABF8u32));
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    write_u32(platform::rel(0x80C6_CEE0usize), local_74);
    write_u32(platform::rel(0x80C6_CEE4usize), local_78);
    write_u32(platform::rel(0x80C6_CEE8usize), local_7c);
    write_u32(platform::rel(0x80C6_CEECusize), local_68);
    write_u32(platform::rel(0x80C6_CEF0usize), local_6c);
    write_u32(platform::rel(0x80C6_CEF4usize), local_70);
    write_u32(platform::rel(0x80C6_CEF8usize), local_5c);
    write_u32(platform::rel(0x80C6_CEFCusize), local_60);
    write_u32(platform::rel(0x80C6_CF00usize), local_64);
    write_u32(platform::rel(0x80C6_CED4usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CF04usize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CED4u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CEC8u32), local_60, local_5c, local_70, local_6c, local_68);
    let global_55 = read_u32(platform::rel(0x80C5_AAE0usize));
    let global_56 = read_u32(platform::rel(0x80C5_AAE4usize));
    let global_57 = read_u32(platform::rel(0x80C5_AAE8usize));
    let global_58 = read_u32(platform::rel(0x80C5_AAECusize));
    let global_59 = read_u32(platform::rel(0x80C5_AAF0usize));
    let global_60 = read_u32(platform::rel(0x80C5_AAF4usize));
    let global_61 = read_u32(platform::rel(0x80C5_AAF8usize));
    let global_62 = read_u32(platform::rel(0x80C5_AAFCusize));
    let global_63 = read_u32(platform::rel(0x80C5_AB00usize));
    write_u32(stack + 0x30, global_55);
    write_u32(stack + 0x34, global_56);
    write_u32(stack + 0x38, global_57);
    write_u32(stack + 0x3C, global_58);
    write_u32(stack + 0x40, global_59);
    write_u32(stack + 0x44, global_60);
    write_u32(stack + 0x48, global_61);
    write_u32(stack + 0x4C, global_62);
    write_u32(stack + 0x50, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6830usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_19 = method_call(platform::rel(0x80C5_AAF8u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80C6_CF14u32), platform::rel(0x80C5_AC20u32));
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    write_u32(platform::rel(0x80C6_CF20usize), local_50);
    write_u32(platform::rel(0x80C6_CF24usize), local_54);
    write_u32(platform::rel(0x80C6_CF28usize), local_58);
    write_u32(platform::rel(0x80C6_CF2Cusize), local_44);
    write_u32(platform::rel(0x80C6_CF30usize), local_48);
    write_u32(platform::rel(0x80C6_CF34usize), local_4c);
    write_u32(platform::rel(0x80C6_CF38usize), local_38);
    write_u32(platform::rel(0x80C6_CF3Cusize), local_3c);
    write_u32(platform::rel(0x80C6_CF40usize), local_40);
    write_u32(platform::rel(0x80C6_CF14usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CF44usize), result_19);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CF14u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CF08u32), local_3c, local_38, local_4c, local_48, local_44);
    let global_64 = read_u32(platform::rel(0x80C5_AB04usize));
    let global_65 = read_u32(platform::rel(0x80C5_AB08usize));
    let global_66 = read_u32(platform::rel(0x80C5_AB0Cusize));
    let global_67 = read_u32(platform::rel(0x80C5_AB10usize));
    let global_68 = read_u32(platform::rel(0x80C5_AB14usize));
    let global_69 = read_u32(platform::rel(0x80C5_AB18usize));
    let global_70 = read_u32(platform::rel(0x80C5_AB1Cusize));
    let global_71 = read_u32(platform::rel(0x80C5_AB20usize));
    let global_72 = read_u32(platform::rel(0x80C5_AB24usize));
    write_u32(stack + 0xC, global_64);
    write_u32(stack + 0x10, global_65);
    write_u32(stack + 0x14, global_66);
    write_u32(stack + 0x18, global_67);
    write_u32(stack + 0x1C, global_68);
    write_u32(stack + 0x20, global_69);
    write_u32(stack + 0x24, global_70);
    write_u32(stack + 0x28, global_71);
    write_u32(stack + 0x2C, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_6820usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_22 = method_call(platform::rel(0x80C5_AB1Cu32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80C6_CF54u32), platform::rel(0x80C5_AC4Cu32));
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    write_u32(platform::rel(0x80C6_CF60usize), local_2c);
    write_u32(platform::rel(0x80C6_CF64usize), local_30);
    write_u32(platform::rel(0x80C6_CF68usize), local_34);
    write_u32(platform::rel(0x80C6_CF6Cusize), local_20);
    write_u32(platform::rel(0x80C6_CF70usize), local_24);
    write_u32(platform::rel(0x80C6_CF74usize), local_28);
    write_u32(platform::rel(0x80C6_CF78usize), local_14);
    write_u32(platform::rel(0x80C6_CF7Cusize), local_18);
    write_u32(platform::rel(0x80C6_CF80usize), local_1c);
    write_u32(platform::rel(0x80C6_CF54usize), platform::rel(0x80C5_AC74u32));
    write_u32(platform::rel(0x80C6_CF84usize), result_22);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_24 = method_call(platform::rel(0x80C6_CF54u32), platform::rel(0x80C0_67C0u32), platform::rel(0x80C6_CF48u32), local_18, local_14, local_28, local_24, local_20);
    let global_73 = u32::from(read_u8(platform::rel(0x80C6_CF88usize)));
    let chosen: u32;
    if (global_73 as i8 as u32) == 0 {
        let global_74 = read_f32(platform::rel(0x80C5_7334usize));
        let global_75 = read_f32(platform::rel(0x80C5_7338usize));
        let global_76 = read_f32(platform::rel(0x80C5_72F8usize));
        write_f32(stack, global_74);
        write_f32(stack + 4, global_75);
        write_f32(stack + 8, global_76);
        write_f32(platform::rel(0x80C5_A260usize), global_74);
        write_f32(platform::rel(0x80C5_A264usize), global_75);
        write_f32(platform::rel(0x80C5_A268usize), global_76);
        write_u8(platform::rel(0x80C6_CF88usize), 1);
        chosen = platform::rel(0x80C5_A244u32);
    } else {
        chosen = result_24;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C06760` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c06760(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C068A0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c06980_80c068a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C0_6980usize), field_30);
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
/// - Address: `0x80C06AF0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c06af0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07010` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c07010(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C5_AD34usize));
    let global_2 = read_f32(platform::rel(0x80C5_AD30usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C5_AD3Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_AD38usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_ACF0u32)
}

/// Calls `0x80C389B0`.
///
/// # Original (untabled)
/// - Address: `0x80C070B0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_80c389b0_80c070b0(this: usize) -> u32 {
    call1(platform::rel(0x80C3_89B0usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_AD34usize));
    let global_2 = read_f32(platform::rel(0x80C5_AD30usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C5_AD3Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_AD38usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_ACF0u32)
}

/// Calls `0x80C38A00`.
///
/// # Original (untabled)
/// - Address: `0x80C07110` (`d_en_bossNP`), 100 bytes.
pub unsafe fn call_80c38a00_80c07110(this: usize) -> u32 {
    call1(platform::rel(0x80C3_8A00usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_AD44usize));
    let global_2 = read_f32(platform::rel(0x80C5_AD40usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C5_AD4Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_AD48usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_ACF0u32)
}

/// Calls `0x80C38230`.
///
/// # Original (untabled)
/// - Address: `0x80C07170` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c38230_80c07170(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_8230usize), arg3);
    result
}

/// Calls `0x80C38260`.
///
/// # Original (untabled)
/// - Address: `0x80C07180` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c38260_80c07180(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_8260usize), arg3);
    result
}

/// Calls `0x80C38270`.
///
/// # Original (untabled)
/// - Address: `0x80C07190` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c38270_80c07190(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_8270usize), arg3);
    result
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C071A0` (`d_en_bossNP`), 100 bytes.
pub unsafe fn call_80064680_80c071a0(this: usize) -> u32 {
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
    let result = method_call(0x10B, this as u32, field_764, stack as u32, 0, 0, field_778, field_774);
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
/// - Address: `0x80C07210` (`d_en_bossNP`), 180 bytes.
pub unsafe fn step_through_80064680_80c07210(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7f3a8c58 = read_u32(((arg4 << 2).wrapping_add(platform::rel(0x80C5_73A8u32))) as usize);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    let field_e90 = read_f32(this + 0xE90);
    write_f32(stack + 4, field_e90);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let result = call6(0x8006_4680, 0xFC, this as u32, field_7f3a8c58, stack as u32, 0, 0);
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

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x80C072D0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn call_80162d00_80c072d0(this: usize) -> u32 {
    let field_e74 = read_u32(this + 0xE74);
    if field_e74 == 0 {
        return 0;
    }
    let result = call1(0x8016_2D00, field_e74);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C072F0` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_virtual_80c072f0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let global = read_u16(platform::rel(0x80C5_ACF2usize)) as i16 as u32;
        chosen = global;
    } else {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_2 != 0 {
            let global_2 = read_u16(platform::rel(0x80C5_ACF4usize)) as i16 as u32;
            chosen_2 = global_2;
        } else {
            let global_3 = read_u16(platform::rel(0x80C5_ACF6usize)) as i16 as u32;
            chosen_2 = global_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07380` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_virtual_80c07380(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_2, object_5f8 as u32);
    if result != 0 {
        let global = read_u16(platform::rel(0x80C5_ACF8usize)) as i16 as u32;
        write_u32(this + 0x798, global);
    } else {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method, object_5f8_2 as u32);
        if result_2 != 0 {
            let global_2 = read_u16(platform::rel(0x80C5_ACFAusize)) as i16 as u32;
            write_u32(this + 0x798, global_2);
        } else {
            let global_3 = read_u16(platform::rel(0x80C5_ACFCusize)) as i16 as u32;
            write_u32(this + 0x798, global_3);
        }
    }
    platform::rel(0x80C5_ACF0u32)
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C07420` (`d_en_bossNP`), 72 bytes.
pub unsafe fn get_0_80c07420() -> f32 {
    let global = read_f32(platform::rel(0x80C5_AD08usize));
    global
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80C07430` (`d_en_bossNP`), 56 bytes.
pub unsafe fn query_0_80c07430() -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u16(platform::rel(0x80C5_AD0Cusize)) as i16 as u32;
    write_u32(stack, 0x4330_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_73B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_73B0usize) + 4)));
    write_u32(stack + 4, global ^ 0x8000_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    fsubs(local_8, global_2)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07530` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_virtual_80c07530(this: usize) -> u32 {
    let field_5f4 = read_u32(this + 0x5F4);
    let chosen: u32;
    if field_5f4 != 0 {
        chosen = 0;
    } else {
        let field_1130 = u32::from(read_u8(this + 0x1130));
        let chosen_2: u32;
        if field_1130 != 0 {
            chosen_2 = 0;
        } else {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394 + 0x28) as usize;
            let result = call1(method_4, (this + 0x394) as u32);
            let vtable = read_u32(result as usize) as usize;
            let method_2 = read_u32(vtable + 0x14) as usize;
            let result_2 = call2(method_2, result, platform::rel(0x80C6_D11Cu32));
            let chosen_3: u32;
            if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                chosen_3 = 0;
            } else {
                let field_1ea = u32::from(read_u8(this + 0x1EA));
                let chosen_4: u32;
                if field_1ea == 0 {
                    chosen_4 = 0;
                } else {
                    let field_794 = read_u32(this + 0x794);
                    let chosen_5: u32;
                    if field_794 & 2 != 0 {
                        chosen_5 = 0;
                    } else {
                        let object_394_2 = read_u32(this + 0x394) as usize;
                        let method = read_u32(object_394_2 + 0x28) as usize;
                        let result_3 = call1(method, (this + 0x394) as u32);
                        let vtable_2 = read_u32(result_3 as usize) as usize;
                        let method_3 = read_u32(vtable_2 + 0x14) as usize;
                        let result_4 = call2(method_3, result_3, platform::rel(0x80C6_D0DCu32));
                        chosen_5 = (((0u32.wrapping_sub(result_4) | result_4) >> 31).leading_zeros()) >> 5;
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07630` (`d_en_bossNP`), 136 bytes.
pub unsafe fn step_through_8006cde0_80c07630(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_3 = call1(method, this as u32);
    let chosen: u32;
    if result_3 != 0 {
        let method_call = platform::guest_fn!(platform::rel(0x8067_12C0usize), fn(u32) -> f32);
        let result_4 = method_call(result_3);
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80C5_AD14usize));
        if field_b0 < fsubs(f64::from(result_4), f64::from(global)) {
            write_f32(this + 0xB0, fsubs(f64::from(result_4), f64::from(global)));
            write_u8(this + 0x1130, 0);
        } else {
            write_u8(this + 0x1130, 1);
        }
        chosen = platform::rel(0x80C5_ACF0u32);
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C076C0` (`d_en_bossNP`), 192 bytes.
pub unsafe fn step_through_8023a0b0_80c076c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_AD50u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_73B8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_73BCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    write_u8(this + 0xFF8, 0);
    let global_3 = read_f32(platform::rel(0x80C5_AD18usize));
    write_f32(this + 0xEC, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_AD1Cusize));
    write_f32(this + 0x114, -global_4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x67C) as usize;
    call2(method_2, this as u32, platform::rel(0x80C5_ACF0u32));
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x55C) as usize;
    let result_6 = call1(method, this as u32);
    result_6
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C07780` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c07780(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x471, 0);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C077A0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c077a0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x540, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C07A70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c07a70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C07C90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c07c90() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07CA0` (`d_en_bossNP`), 296 bytes.
pub unsafe fn step_through_8006fa40_80c07ca0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_5 = read_u32(object_604 + 0x1C) as usize;
    call1(method_5, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60 + 0x674) as usize;
    call1(method_7, this as u32);
    let result_3 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_3 != 0 {
        let global = read_f32(platform::rel(0x80C5_7390usize));
        write_f32(this + 0xE8, global);
    }
    let result_4 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_4 != 0 {
        let field_ff8 = u32::from(read_u8(this + 0xFF8));
        if field_ff8 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_2 + 0x678) as usize;
            call1(method_4, this as u32);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0x658) as usize;
            let result_6 = call1(method_3, this as u32);
            if result_6 != 0 {
                call1(platform::rel(0x8067_0FA0usize), result_6);
                let object_60_4 = read_u32(result_6.wrapping_add(0x60) as usize) as usize;
                let method = read_u32(object_60_4 + 0xD4) as usize;
                call2(method, result_6, platform::rel(0x8082_9C70u32));
            }
        }
    }
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_5 + 0x658) as usize;
    let result_9 = call1(method_2, this as u32);
    let field_8b4 = u32::from(read_u8(result_9.wrapping_add(0x8B4) as usize));
    let chosen: u32;
    if field_8b4 != 0 {
        call1(platform::rel(0x8067_0FA0usize), result_9);
        let object_60_6 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_6 + 0xD4) as usize;
        let result_11 = call2(method_6, this as u32, platform::rel(0x80C6_D05Cu32));
        chosen = result_11;
    } else {
        chosen = result_9;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C07DD0` (`d_en_bossNP`), 388 bytes.
pub unsafe fn step_through_8023a0b0_80c07dd0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_AD80u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_73B8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_73BCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_5 = call1(method, this as u32);
    if result_5 != 0 {
        let object_60_2 = read_u32(result_5.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, result_5, platform::rel(0x8082_9C30u32));
        let field_ffc = read_u32(this + 0xFFC);
        write_u32(this + 0xFFC, field_ffc.wrapping_add(1));
    }
    write_u8(this + 0xFF8, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8590usize));
    let global_4 = read_f32(platform::rel(0x80C5_AD00usize));
    let global_5 = read_u16(platform::rel(0x80C5_AD04usize)) as i16 as u32;
    let field_e84 = read_f32(this + 0xE84);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack + 0x14, global_5 ^ 0x8000_0000);
    write_u32(stack + 0x10, 0x4330_0000);
    write_f32(stack + 8, fadds(f64::from(field_e84), f64::from((f64::from(global_3) * f64::from(global_4)) as f32)));
    write_f32(stack + 0xC, fsubs(f64::from(field_e84), f64::from((f64::from(global_3) * f64::from(global_4)) as f32)));
    let field_ac = read_f32(this + 0xAC);
    let field_0 = read_f32((((stack + 8) as u32).wrapping_add(field_348 << 2)) as usize);
    let global_6 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_73B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_73B0usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let chosen: u32;
    if result_5 != 0 {
        let method_call = platform::guest_fn!(platform::rel(0x8067_1240usize), fn(u32, u32, f32, f32, f32) -> u32);
        let result_7 = method_call(result_5, field_348, global_6 as f32, fsubs(f64::from(field_0), f64::from(field_ac)), field_0);
        write_u32(stack + 0x14, result_7 ^ 0x8000_0000);
        let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_73B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_73B0usize) + 4)));
        write_u32(stack + 0x10, 0x4330_0000);
        let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        write_f32(this + 0x1000, (f64::from((f64::from(fsubs(f64::from(field_0), f64::from(field_ac))) / f64::from(fsubs(local_18, global_6))) as f32) / f64::from(fsubs(local_18_2, global_7))) as f32);
        chosen = result_7;
    } else {
        chosen = (stack + 8) as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C07F60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c07f60() {
}

/// Stores 2 fields, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80C08180` (`d_en_bossNP`), 24 bytes.
pub unsafe fn copy_into_360_80c08180(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(this + 0x360, 1);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C081A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c081a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C08450` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c08450() {
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08460` (`d_en_bossNP`), 536 bytes.
pub unsafe fn step_through_8006fa40_80c08460(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_8 = read_u32(object_604 + 0x1C) as usize;
    call1(method_8, (this + 0x604) as u32);
    let field_ff8 = u32::from(read_u8(this + 0xFF8));
    if field_ff8 != 0 {
        let global = read_f32(platform::rel(0x80C5_7390usize));
        write_f32(this + 0xE8, global);
    } else {
        let field_1000 = read_f32(this + 0x1000);
        write_f32(this + 0xE8, field_1000);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60 + 0x674) as usize;
    call1(method_4, this as u32);
    let result_3 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_3 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_7390usize));
        write_f32(this + 0xE8, global_2);
    }
    let field_1004 = read_u16(this + 0x1004) as i16 as u32;
    let global_3 = read_f32(platform::rel(0x80C5_AD20usize));
    let method_call = platform::guest_fn!(platform::rel(0x80C0_77C0usize), fn(u32, u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0x102) as u32, field_1004, global_3);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
            let chosen_2: u32;
            if result_5 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_2 + 0x4B0) as usize;
                call1(method_3, this as u32);
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_3 + 0xD4) as usize;
                let result_7 = call2(method_2, this as u32, platform::rel(0x80C6_FAB4u32));
                write_u8(this + 0x1130, 0);
                chosen_2 = result_7;
            } else {
                chosen_2 = result_5;
            }
            return chosen_2;
        }
        chosen = result_4;
    } else {
        let result_8 = call1(0x8016_9020, (this + 0x644) as u32);
        if result_8 != 0 {
            let field_ff8_2 = u32::from(read_u8(this + 0xFF8));
            if field_ff8_2 != 0 {
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_4 + 0x678) as usize;
                call1(method_6, this as u32);
            }
        }
        call1(platform::rel(0x80C3_8900usize), this as u32);
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_7 = read_u32(object_60_5 + 0x658) as usize;
        let result_11 = call1(method_7, this as u32);
        if result_11 != 0 {
            let field_8b4 = u32::from(read_u8(result_11.wrapping_add(0x8B4) as usize));
            if field_8b4 != 0 {
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_5 = read_u32(object_60_6 + 0x680) as usize;
                call1(method_5, this as u32);
                call1(platform::rel(0x8067_0FA0usize), result_11);
                let result_14 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_AD88u32));
                write_u32(stack, result_14);
                call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
                let global_4 = read_f32(platform::rel(0x80C5_73B8usize));
                let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
                method_call((this + 0x604) as u32, (this + 0x644) as u32, global_4);
                let global_5 = read_f32(platform::rel(0x80C5_73BCusize));
                let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
                method_call((this + 0x644) as u32, global_5);
                let object_60_7 = read_u32(result_11.wrapping_add(0x60) as usize) as usize;
                let method = read_u32(object_60_7 + 0xD4) as usize;
                call2(method, result_11, platform::rel(0x8082_9CB0u32));
                let field_360_2 = read_u32(this + 0x360);
                let global_6 = read_f32(platform::rel(0x80C5_7390usize));
                write_f32(this + 0xE8, global_6);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
        }
        chosen = result_11;
    }
    chosen
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C08680` (`d_en_bossNP`), 36 bytes.
pub unsafe fn call_slot_24_80c08680(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x472, 0);
    result
}

/// Calls `0x80C3AAA0`.
///
/// # Original (untabled)
/// - Address: `0x80C086A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c3aaa0_80c086a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_AAA0usize), arg3);
    result
}

/// Calls `0x80C3AAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C086B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c3aaf0_80c086b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_AAF0usize), arg3);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C08A30` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c08a30() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7390usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C08A40` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c08a40() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7390usize));
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08A50` (`d_en_bossNP`), 60 bytes.
pub unsafe fn step_through_80c3ae00_80c08a50(this: usize) -> u32 {
    call1(platform::rel(0x80C3_AE00usize), this as u32);
    let result_2 = call1(0x8008_C380, (this + 0x148) as u32);
    write_u32(this + 0x360, 1);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08A90` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_80c3af50_80c08a90(arg3: u32) -> u32 {
    call1(platform::rel(0x80C3_AF50usize), arg3);
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08AD0` (`d_en_bossNP`), 328 bytes.
pub unsafe fn step_through_80c3af60_80c08ad0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C3_AF60usize), this as u32);
    let result_2 = call2(0x8016_2D50, 0x1E, 0);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let chosen_2: u32;
            if result_2 != 0 {
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32);
                let result_3 = method_call(result_2);
                let global = read_u16(platform::rel(0x80C5_AD2Cusize)) as i16 as u32;
                write_u32(stack, 0x4330_0000);
                let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_73B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_73B0usize) + 4)));
                write_u32(stack + 4, global ^ 0x8000_0000);
                let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_2)) * f64::from(result_3)) as f32));
                let local_14 = read_u32(stack + 0xC);
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC10usize), fn(u32, u32, u32, f32, f32) -> u32);
                let result_4 = method_call(result_2, platform::rel(0x80C5_0000u32), global, result_3, global_2 as f32);
                let chosen_3: u32;
                if result_4 != 0 {
                    let global_3 = read_u16(platform::rel(0x80C5_AD2Cusize)) as i16 as u32;
                    chosen_3 = global_3 & 0xFF;
                } else {
                    chosen_3 = local_14;
                }
                let object_60 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60 + 0x658) as usize;
                let result_5 = call1(method_2, this as u32);
                write_u8(result_5.wrapping_add(0x89D) as usize, chosen_3 as u8);
                chosen_2 = result_5;
            } else {
                chosen_2 = result_2;
            }
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_4: u32;
            if field_500 == 0 {
                let result_6 = call1(platform::rel(0x80C0_7870usize), this as u32);
                chosen_4 = result_6;
            } else {
                chosen_4 = chosen_2;
            }
            return chosen_4;
        }
        chosen = result_2;
    } else {
        let chosen_5: u32;
        if result_2 != 0 {
            let object_394 = read_u32(result_2.wrapping_add(0x394) as usize) as usize;
            let method_3 = read_u32(object_394 + 0x28) as usize;
            let result_7 = call1(method_3, result_2.wrapping_add(0x394));
            let vtable = read_u32(result_7 as usize) as usize;
            let method = read_u32(vtable + 0x14) as usize;
            let result_8 = call2(method, result_7, platform::rel(0x8082_BD84u32));
            if (0u32.wrapping_sub(result_8) | result_8) >> 31 != 0 {
                let field_360_2 = read_u32(this + 0x360);
                write_u16(this + 0x500, 0x6E);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
            chosen_5 = result_8;
        } else {
            chosen_5 = result_2;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08C20` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_virtual_80c08c20(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x658) as usize;
    let result = call1(method_2, this as u32);
    let global = read_f32(platform::rel(0x80C5_73BCusize));
    write_f32(result.wrapping_add(0x8A4) as usize, global);
    let object_60_2 = read_u32(result.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    call2(method, result, platform::rel(0x8082_9B70u32));
    let object_ff0 = read_u32(this + 0xFF0) as usize;
    let object_60_3 = read_u32(object_ff0 + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_4, object_ff0 as u32, platform::rel(0x8082_D004u32));
    let object_ff4 = read_u32(this + 0xFF4) as usize;
    let object_60_4 = read_u32(object_ff4 + 0x60) as usize;
    let method_3 = read_u32(object_60_4 + 0xD4) as usize;
    let result_4 = call2(method_3, object_ff4 as u32, platform::rel(0x8082_D004u32));
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 8);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C08CD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c08cd0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08CE0` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_8006cde0_80c08ce0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C0_7870usize), this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7390usize));
        write_f32(this + 0xEC, global);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    let result_6 = call2(method_2, this as u32, platform::rel(0x80C6_D1A0u32));
    result_6
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80C08D70` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_360_80c08d70(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C08EE0` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_8023a0b0_80c08ee0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_AD90u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_7390usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_73BCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    write_u8(this + 0x432, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x98) as usize;
    call1(method_2, this as u32);
    let global_3 = read_f32(platform::rel(0x80C5_7390usize));
    let global_4 = read_f32(platform::rel(0x80C5_738Cusize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_6 = method_call(this as u32, (this + 0xAC) as u32, global_3);
    let global_5 = read_f32(platform::rel(0x80C5_73E0usize));
    write_u8(this + 0x348, result_6 as u8);
    let field_7fbd3e5c = read_u16(((result_6.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_f32(this + 0xB4, global_5);
    write_u16(this + 0xEB8, 0);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_u32(this + 0x794, 1);
    write_u32(this + 0x360, 1);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x598) as usize;
    let result_7 = call3(method, this as u32, field_7fbd3e5c, result_6.rotate_left(1) & 0x1FE);
    result_7
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C08FF0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c08ff0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x478, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C09010` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c09010() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C09020` (`d_en_bossNP`), 416 bytes.
pub unsafe fn step_through_8006cde0_80c09020(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_6 = read_u32(object_604 + 0x1C) as usize;
    call1(method_6, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x54C) as usize;
    let result_4 = call1(method, this as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
            if result_5 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let global = read_f32(platform::rel(0x80C5_73BCusize));
                let method_2 = read_u32(object_60_2 + 0x550) as usize;
                let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
                method_call(this as u32, global);
                let object_544 = read_u32(this + 0x544) as usize;
                let method_4 = read_u32(object_544 + 0x24) as usize;
                call3(method_4, (this + 0x544) as u32, 0x545, 0);
                let field_360_2 = read_u32(this + 0x360);
                let global_2 = read_f32(platform::rel(0x80C5_AD24usize));
                write_f32(this + 0xEC, global_2);
                let global_3 = read_f32(platform::rel(0x80C5_AD28usize));
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                write_f32(this + 0x114, -global_3);
                return field_360_2;
            }
            return result_5;
        }
        if field_360 == 3 {
            write_u32(this + 0x274, 0);
            let result_8 = call2(0x8016_2D50, 0x10B, 0);
            let chosen_2: u32;
            if result_8 == 0 {
                let result_9 = call2(0x8006_4F50, this as u32, 0);
                chosen_2 = result_9;
            } else {
                chosen_2 = result_8;
            }
            return chosen_2;
        }
        chosen = result_4;
    } else {
        let field_ec = read_f32(this + 0xEC);
        let global_4 = read_f32(platform::rel(0x80C5_7390usize));
        let chosen_3: u32;
        if field_ec <= global_4 {
            let object_ff0 = read_u32(this + 0xFF0) as usize;
            let object_60_3 = read_u32(object_ff0 + 0x60) as usize;
            let method_5 = read_u32(object_60_3 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_5, fn(u32, u32, f32) -> u32);
            method_call(object_ff0 as u32, platform::rel(0x8082_D044u32), field_ec);
            let object_ff4 = read_u32(this + 0xFF4) as usize;
            let object_60_4 = read_u32(object_ff4 + 0x60) as usize;
            let method_3 = read_u32(object_60_4 + 0xD4) as usize;
            call2(method_3, object_ff4 as u32, platform::rel(0x8082_D044u32));
            let pointer = read_u32(0x8042_9D40) as usize;
            let object_18 = read_u32(pointer + 0x18) as usize;
            if (object_18 as u32) != 0 {
                write_u32(object_18 + 0x3D4, 1);
                write_u32(object_18 + 0x45C, 1);
                let field_360_3 = read_u32(this + 0x360);
                write_u32(this + 0x360, field_360_3.wrapping_add(1));
                return field_360_3;
            }
            chosen_3 = object_18 as u32;
        } else {
            chosen_3 = platform::rel(0x80C5_0000u32);
        }
        chosen = chosen_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C091C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c091c0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C091D0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_virtual_80c091d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4B0) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, 0x8035_82C4);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C09230` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c09230() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C09240` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c09240() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73E8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C09250` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c09250() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73F0usize));
    global
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C09260` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c09260() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C09270` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c09270() {
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C09280` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c09280(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x474, 0);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C092A0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c092a0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73F4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C092B0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c092b0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73F8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C092C0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c092c0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73BCusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C092D0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c092d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7398usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C092E0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c092e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73FCusize));
    global
}

/// Returns 4096.
///
/// # Original (untabled)
/// - Address: `0x80C092F0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_4096_80c092f0() -> u32 {
    0x1000
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C09300` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c09300() -> f32 {
    let global = read_f32(platform::rel(0x80C5_73E4usize));
    global
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C09310` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c09310() -> u32 {
    0
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C09320` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c09320(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_D01Cu32));
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C09340` (`d_en_bossNP`), 212 bytes.
pub unsafe fn step_through_8016d4b0_80c09340(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x1008) as u32) != 0 {
            if ((this + 0x1008) as u32) != 0 {
                write_u32(this + 0x1008, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x1008) as u32, 0x8032_9958);
                if ((this + 0x1008) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x1008) as u32, 0);
                }
            }
        }
        if (this as u32) != 0 {
            if ((this + 0xEC4) as u32) != 0 {
                if ((this + 0xEC4) as u32) != 0 {
                    write_u32(this + 0xEC4, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0xEC4) as u32, 0x8032_9958);
                    if ((this + 0xEC4) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xEC4) as u32, 0);
                    }
                }
            }
            call2(0x800A_8B10, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 27 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C09420` (`d_en_bossNP`), 2196 bytes.
pub unsafe fn step_through_8015f7c0_80c09420(value1: f32, value2: f32, value3: f32, value4: f32, value5: f32) -> u32 {
    // The original's frame of 0x1c0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 110]);
    let stack = locals.as_mut_ptr() as usize;
    let global = u32::from(read_u8(platform::rel(0x80C6_D210usize)));
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    let chosen_4: f32;
    let chosen_5: f32;
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(platform::rel(0x80C5_7390usize));
        let global_3 = read_f32(platform::rel(0x80C5_7400usize));
        let global_4 = read_f32(platform::rel(0x80C5_73C8usize));
        let global_5 = read_f32(platform::rel(0x80C5_73FCusize));
        let global_6 = read_f32(platform::rel(0x80C5_73E4usize));
        let global_7 = read_f32(platform::rel(0x80C5_7404usize));
        write_f32(stack + 0x18, global_2);
        write_f32(stack + 0x1C, global_4);
        write_f32(platform::rel(0x80C5_AD30usize), global_2);
        write_f32(platform::rel(0x80C5_AD34usize), global_4);
        write_f32(stack + 0x10, global_5);
        write_f32(stack + 0x14, global_3);
        write_f32(platform::rel(0x80C5_AD38usize), global_5);
        write_f32(platform::rel(0x80C5_AD3Cusize), global_3);
        write_f32(stack + 8, global_2);
        write_f32(stack + 0xC, global_6);
        write_f32(platform::rel(0x80C5_AD40usize), global_2);
        write_f32(platform::rel(0x80C5_AD44usize), global_6);
        write_f32(stack, global_7);
        write_f32(stack + 4, global_3);
        write_f32(platform::rel(0x80C5_AD48usize), global_7);
        write_f32(platform::rel(0x80C5_AD4Cusize), global_3);
        write_u8(platform::rel(0x80C6_D210usize), 1);
        chosen = global_6;
        chosen_2 = global_3;
        chosen_3 = global_5;
        chosen_4 = global_4;
        chosen_5 = global_2;
    } else {
        chosen = value1;
        chosen_2 = value2;
        chosen_3 = value3;
        chosen_4 = value4;
        chosen_5 = value5;
    }
    let global_8 = read_u32(platform::rel(0x80C5_B4B8usize));
    let global_9 = read_u32(platform::rel(0x80C5_B4BCusize));
    let global_10 = read_u32(platform::rel(0x80C5_B4C0usize));
    let global_11 = read_u32(platform::rel(0x80C5_B4C4usize));
    let global_12 = read_u32(platform::rel(0x80C5_B4C8usize));
    let global_13 = read_u32(platform::rel(0x80C5_B4CCusize));
    let global_14 = read_u32(platform::rel(0x80C5_B4D0usize));
    let global_15 = read_u32(platform::rel(0x80C5_B4D4usize));
    let global_16 = read_u32(platform::rel(0x80C5_B4D8usize));
    write_u32(stack + 0x164, global_8);
    write_u32(stack + 0x168, global_9);
    write_u32(stack + 0x16C, global_10);
    write_u32(stack + 0x170, global_11);
    write_u32(stack + 0x174, global_12);
    write_u32(stack + 0x178, global_13);
    write_u32(stack + 0x17C, global_14);
    write_u32(stack + 0x180, global_15);
    write_u32(stack + 0x184, global_16);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x80C6_CFA0u32), platform::rel(0x80C5_B620u32), platform::rel(0x80C5_B4D0u32), global_15, global_14, global_13, global_12, global_11, chosen, chosen_2, chosen_3, chosen_4, chosen_5);
    let local_184 = read_u32(stack + 0x17C);
    let local_188 = read_u32(stack + 0x180);
    let local_18c = read_u32(stack + 0x184);
    let local_178 = read_u32(stack + 0x170);
    let local_17c = read_u32(stack + 0x174);
    let local_180 = read_u32(stack + 0x178);
    let local_16c = read_u32(stack + 0x164);
    let local_170 = read_u32(stack + 0x168);
    let local_174 = read_u32(stack + 0x16C);
    write_u32(platform::rel(0x80C6_CFA0usize), platform::rel(0x80C5_B7F4u32));
    write_u32(platform::rel(0x80C6_CFACusize), local_184);
    write_u32(platform::rel(0x80C6_CFB0usize), local_188);
    write_u32(platform::rel(0x80C6_CFB4usize), local_18c);
    write_u32(platform::rel(0x80C6_CFB8usize), local_178);
    write_u32(platform::rel(0x80C6_CFBCusize), local_17c);
    write_u32(platform::rel(0x80C6_CFC0usize), local_180);
    write_u32(platform::rel(0x80C6_CFC4usize), local_16c);
    write_u32(platform::rel(0x80C6_CFC8usize), local_170);
    write_u32(platform::rel(0x80C6_CFCCusize), local_174);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CFA0u32), platform::rel(0x80C0_9CC0u32), platform::rel(0x80C6_CF90u32), local_170, local_16c, local_180, local_17c, local_178);
    let global_17 = read_u32(platform::rel(0x80C5_B4DCusize));
    let global_18 = read_u32(platform::rel(0x80C5_B4E0usize));
    let global_19 = read_u32(platform::rel(0x80C5_B4E4usize));
    let global_20 = read_u32(platform::rel(0x80C5_B4E8usize));
    let global_21 = read_u32(platform::rel(0x80C5_B4ECusize));
    let global_22 = read_u32(platform::rel(0x80C5_B4F0usize));
    let global_23 = read_u32(platform::rel(0x80C5_B4F4usize));
    let global_24 = read_u32(platform::rel(0x80C5_B4F8usize));
    let global_25 = read_u32(platform::rel(0x80C5_B4FCusize));
    write_u32(stack + 0x140, global_17);
    write_u32(stack + 0x144, global_18);
    write_u32(stack + 0x148, global_19);
    write_u32(stack + 0x14C, global_20);
    write_u32(stack + 0x150, global_21);
    write_u32(stack + 0x154, global_22);
    write_u32(stack + 0x158, global_23);
    write_u32(stack + 0x15C, global_24);
    write_u32(stack + 0x160, global_25);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CFE0u32), platform::rel(0x80C5_B648u32), platform::rel(0x80C5_B4F4u32), global_24, global_23, global_22, global_21, global_20);
    let local_160 = read_u32(stack + 0x158);
    let local_164 = read_u32(stack + 0x15C);
    let local_168 = read_u32(stack + 0x160);
    let local_154 = read_u32(stack + 0x14C);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_148 = read_u32(stack + 0x140);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    write_u32(platform::rel(0x80C6_CFE0usize), platform::rel(0x80C5_B7F4u32));
    write_u32(platform::rel(0x80C6_CFECusize), local_160);
    write_u32(platform::rel(0x80C6_CFF0usize), local_164);
    write_u32(platform::rel(0x80C6_CFF4usize), local_168);
    write_u32(platform::rel(0x80C6_CFF8usize), local_154);
    write_u32(platform::rel(0x80C6_CFFCusize), local_158);
    write_u32(platform::rel(0x80C6_D000usize), local_15c);
    write_u32(platform::rel(0x80C6_D004usize), local_148);
    write_u32(platform::rel(0x80C6_D008usize), local_14c);
    write_u32(platform::rel(0x80C6_D00Cusize), local_150);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_CFE0u32), platform::rel(0x80C0_9CC0u32), platform::rel(0x80C6_CFD0u32), local_14c, local_148, local_15c, local_158, local_154);
    let global_26 = read_u32(platform::rel(0x80C5_B500usize));
    let global_27 = read_u32(platform::rel(0x80C5_B504usize));
    let global_28 = read_u32(platform::rel(0x80C5_B508usize));
    let global_29 = read_u32(platform::rel(0x80C5_B50Cusize));
    let global_30 = read_u32(platform::rel(0x80C5_B510usize));
    let global_31 = read_u32(platform::rel(0x80C5_B514usize));
    let global_32 = read_u32(platform::rel(0x80C5_B518usize));
    let global_33 = read_u32(platform::rel(0x80C5_B51Cusize));
    let global_34 = read_u32(platform::rel(0x80C5_B520usize));
    write_u32(stack + 0x11C, global_26);
    write_u32(stack + 0x120, global_27);
    write_u32(stack + 0x124, global_28);
    write_u32(stack + 0x128, global_29);
    write_u32(stack + 0x12C, global_30);
    write_u32(stack + 0x130, global_31);
    write_u32(stack + 0x134, global_32);
    write_u32(stack + 0x138, global_33);
    write_u32(stack + 0x13C, global_34);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9DE0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80C5_B518u32), global_33, global_32, global_31, global_30, global_29, global_28, global_27);
    call2(0x8015_F7C0, platform::rel(0x80C6_D01Cu32), platform::rel(0x80C5_B678u32));
    let local_13c = read_u32(stack + 0x134);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_130 = read_u32(stack + 0x128);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_124 = read_u32(stack + 0x11C);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    write_u32(platform::rel(0x80C6_D028usize), local_13c);
    write_u32(platform::rel(0x80C6_D02Cusize), local_140);
    write_u32(platform::rel(0x80C6_D030usize), local_144);
    write_u32(platform::rel(0x80C6_D034usize), local_130);
    write_u32(platform::rel(0x80C6_D038usize), local_134);
    write_u32(platform::rel(0x80C6_D03Cusize), local_138);
    write_u32(platform::rel(0x80C6_D040usize), local_124);
    write_u32(platform::rel(0x80C6_D044usize), local_128);
    write_u32(platform::rel(0x80C6_D048usize), local_12c);
    write_u32(platform::rel(0x80C6_D01Cusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D04Cusize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D01Cu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D010u32), local_128, local_124, local_138, local_134, local_130);
    let global_35 = read_u32(platform::rel(0x80C5_B524usize));
    let global_36 = read_u32(platform::rel(0x80C5_B528usize));
    let global_37 = read_u32(platform::rel(0x80C5_B52Cusize));
    let global_38 = read_u32(platform::rel(0x80C5_B530usize));
    let global_39 = read_u32(platform::rel(0x80C5_B534usize));
    let global_40 = read_u32(platform::rel(0x80C5_B538usize));
    let global_41 = read_u32(platform::rel(0x80C5_B53Cusize));
    let global_42 = read_u32(platform::rel(0x80C5_B540usize));
    let global_43 = read_u32(platform::rel(0x80C5_B544usize));
    write_u32(stack + 0xF8, global_35);
    write_u32(stack + 0xFC, global_36);
    write_u32(stack + 0x100, global_37);
    write_u32(stack + 0x104, global_38);
    write_u32(stack + 0x108, global_39);
    write_u32(stack + 0x10C, global_40);
    write_u32(stack + 0x110, global_41);
    write_u32(stack + 0x114, global_42);
    write_u32(stack + 0x118, global_43);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9DD0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80C5_B53Cu32), global_42, global_41, global_40, global_39, global_38, global_37, global_36);
    call2(0x8015_F7C0, platform::rel(0x80C6_D05Cu32), platform::rel(0x80C5_B6A0u32));
    let local_118 = read_u32(stack + 0x110);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_10c = read_u32(stack + 0x104);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_100 = read_u32(stack + 0xF8);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    write_u32(platform::rel(0x80C6_D068usize), local_118);
    write_u32(platform::rel(0x80C6_D06Cusize), local_11c);
    write_u32(platform::rel(0x80C6_D070usize), local_120);
    write_u32(platform::rel(0x80C6_D074usize), local_10c);
    write_u32(platform::rel(0x80C6_D078usize), local_110);
    write_u32(platform::rel(0x80C6_D07Cusize), local_114);
    write_u32(platform::rel(0x80C6_D080usize), local_100);
    write_u32(platform::rel(0x80C6_D084usize), local_104);
    write_u32(platform::rel(0x80C6_D088usize), local_108);
    write_u32(platform::rel(0x80C6_D05Cusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D08Cusize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D05Cu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D050u32), local_104, local_100, local_114, local_110, local_10c);
    let global_44 = read_u32(platform::rel(0x80C5_B548usize));
    let global_45 = read_u32(platform::rel(0x80C5_B54Cusize));
    let global_46 = read_u32(platform::rel(0x80C5_B550usize));
    let global_47 = read_u32(platform::rel(0x80C5_B554usize));
    let global_48 = read_u32(platform::rel(0x80C5_B558usize));
    let global_49 = read_u32(platform::rel(0x80C5_B55Cusize));
    let global_50 = read_u32(platform::rel(0x80C5_B560usize));
    let global_51 = read_u32(platform::rel(0x80C5_B564usize));
    let global_52 = read_u32(platform::rel(0x80C5_B568usize));
    write_u32(stack + 0xD4, global_44);
    write_u32(stack + 0xD8, global_45);
    write_u32(stack + 0xDC, global_46);
    write_u32(stack + 0xE0, global_47);
    write_u32(stack + 0xE4, global_48);
    write_u32(stack + 0xE8, global_49);
    write_u32(stack + 0xEC, global_50);
    write_u32(stack + 0xF0, global_51);
    write_u32(stack + 0xF4, global_52);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9DC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80C5_B560u32), global_51, global_50, global_49, global_48, global_47, global_46, global_45);
    call2(0x8015_F7C0, platform::rel(0x80C6_D09Cu32), platform::rel(0x80C5_B6C8u32));
    let local_f4 = read_u32(stack + 0xEC);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_e8 = read_u32(stack + 0xE0);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_dc = read_u32(stack + 0xD4);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    write_u32(platform::rel(0x80C6_D0A8usize), local_f4);
    write_u32(platform::rel(0x80C6_D0ACusize), local_f8);
    write_u32(platform::rel(0x80C6_D0B0usize), local_fc);
    write_u32(platform::rel(0x80C6_D0B4usize), local_e8);
    write_u32(platform::rel(0x80C6_D0B8usize), local_ec);
    write_u32(platform::rel(0x80C6_D0BCusize), local_f0);
    write_u32(platform::rel(0x80C6_D0C0usize), local_dc);
    write_u32(platform::rel(0x80C6_D0C4usize), local_e0);
    write_u32(platform::rel(0x80C6_D0C8usize), local_e4);
    write_u32(platform::rel(0x80C6_D09Cusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D0CCusize), result_11);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D09Cu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D090u32), local_e0, local_dc, local_f0, local_ec, local_e8);
    let global_53 = read_u32(platform::rel(0x80C5_B56Cusize));
    let global_54 = read_u32(platform::rel(0x80C5_B570usize));
    let global_55 = read_u32(platform::rel(0x80C5_B574usize));
    let global_56 = read_u32(platform::rel(0x80C5_B578usize));
    let global_57 = read_u32(platform::rel(0x80C5_B57Cusize));
    let global_58 = read_u32(platform::rel(0x80C5_B580usize));
    let global_59 = read_u32(platform::rel(0x80C5_B584usize));
    let global_60 = read_u32(platform::rel(0x80C5_B588usize));
    let global_61 = read_u32(platform::rel(0x80C5_B58Cusize));
    write_u32(stack + 0xB0, global_53);
    write_u32(stack + 0xB4, global_54);
    write_u32(stack + 0xB8, global_55);
    write_u32(stack + 0xBC, global_56);
    write_u32(stack + 0xC0, global_57);
    write_u32(stack + 0xC4, global_58);
    write_u32(stack + 0xC8, global_59);
    write_u32(stack + 0xCC, global_60);
    write_u32(stack + 0xD0, global_61);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9DB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80C5_B584u32), global_60, global_59, global_58, global_57, global_56, global_55, global_54);
    call2(0x8015_F7C0, platform::rel(0x80C6_D0DCu32), platform::rel(0x80C5_B6F0u32));
    let local_d0 = read_u32(stack + 0xC8);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_c4 = read_u32(stack + 0xBC);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_b8 = read_u32(stack + 0xB0);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    write_u32(platform::rel(0x80C6_D0E8usize), local_d0);
    write_u32(platform::rel(0x80C6_D0ECusize), local_d4);
    write_u32(platform::rel(0x80C6_D0F0usize), local_d8);
    write_u32(platform::rel(0x80C6_D0F4usize), local_c4);
    write_u32(platform::rel(0x80C6_D0F8usize), local_c8);
    write_u32(platform::rel(0x80C6_D0FCusize), local_cc);
    write_u32(platform::rel(0x80C6_D100usize), local_b8);
    write_u32(platform::rel(0x80C6_D104usize), local_bc);
    write_u32(platform::rel(0x80C6_D108usize), local_c0);
    write_u32(platform::rel(0x80C6_D0DCusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D10Cusize), result_14);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D0DCu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D0D0u32), local_bc, local_b8, local_cc, local_c8, local_c4);
    let global_62 = read_u32(platform::rel(0x80C5_B590usize));
    let global_63 = read_u32(platform::rel(0x80C5_B594usize));
    let global_64 = read_u32(platform::rel(0x80C5_B598usize));
    let global_65 = read_u32(platform::rel(0x80C5_B59Cusize));
    let global_66 = read_u32(platform::rel(0x80C5_B5A0usize));
    let global_67 = read_u32(platform::rel(0x80C5_B5A4usize));
    let global_68 = read_u32(platform::rel(0x80C5_B5A8usize));
    let global_69 = read_u32(platform::rel(0x80C5_B5ACusize));
    let global_70 = read_u32(platform::rel(0x80C5_B5B0usize));
    write_u32(stack + 0x8C, global_62);
    write_u32(stack + 0x90, global_63);
    write_u32(stack + 0x94, global_64);
    write_u32(stack + 0x98, global_65);
    write_u32(stack + 0x9C, global_66);
    write_u32(stack + 0xA0, global_67);
    write_u32(stack + 0xA4, global_68);
    write_u32(stack + 0xA8, global_69);
    write_u32(stack + 0xAC, global_70);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9DA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_17 = method_call(platform::rel(0x80C5_B5A8u32), global_69, global_68, global_67, global_66, global_65, global_64, global_63);
    call2(0x8015_F7C0, platform::rel(0x80C6_D11Cu32), platform::rel(0x80C5_B718u32));
    let local_ac = read_u32(stack + 0xA4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    write_u32(platform::rel(0x80C6_D128usize), local_ac);
    write_u32(platform::rel(0x80C6_D12Cusize), local_b0);
    write_u32(platform::rel(0x80C6_D130usize), local_b4);
    write_u32(platform::rel(0x80C6_D134usize), local_a0);
    write_u32(platform::rel(0x80C6_D138usize), local_a4);
    write_u32(platform::rel(0x80C6_D13Cusize), local_a8);
    write_u32(platform::rel(0x80C6_D140usize), local_94);
    write_u32(platform::rel(0x80C6_D144usize), local_98);
    write_u32(platform::rel(0x80C6_D148usize), local_9c);
    write_u32(platform::rel(0x80C6_D11Cusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D14Cusize), result_17);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D11Cu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D110u32), local_98, local_94, local_a8, local_a4, local_a0);
    let global_71 = read_u32(platform::rel(0x80C5_B5B4usize));
    let global_72 = read_u32(platform::rel(0x80C5_B5B8usize));
    let global_73 = read_u32(platform::rel(0x80C5_B5BCusize));
    let global_74 = read_u32(platform::rel(0x80C5_B5C0usize));
    let global_75 = read_u32(platform::rel(0x80C5_B5C4usize));
    let global_76 = read_u32(platform::rel(0x80C5_B5C8usize));
    let global_77 = read_u32(platform::rel(0x80C5_B5CCusize));
    let global_78 = read_u32(platform::rel(0x80C5_B5D0usize));
    let global_79 = read_u32(platform::rel(0x80C5_B5D4usize));
    write_u32(stack + 0x68, global_71);
    write_u32(stack + 0x6C, global_72);
    write_u32(stack + 0x70, global_73);
    write_u32(stack + 0x74, global_74);
    write_u32(stack + 0x78, global_75);
    write_u32(stack + 0x7C, global_76);
    write_u32(stack + 0x80, global_77);
    write_u32(stack + 0x84, global_78);
    write_u32(stack + 0x88, global_79);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9D90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80C5_B5CCu32), global_78, global_77, global_76, global_75, global_74, global_73, global_72);
    call2(0x8015_F7C0, platform::rel(0x80C6_D15Cu32), platform::rel(0x80C5_B740u32));
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    write_u32(platform::rel(0x80C6_D168usize), local_88);
    write_u32(platform::rel(0x80C6_D16Cusize), local_8c);
    write_u32(platform::rel(0x80C6_D170usize), local_90);
    write_u32(platform::rel(0x80C6_D174usize), local_7c);
    write_u32(platform::rel(0x80C6_D178usize), local_80);
    write_u32(platform::rel(0x80C6_D17Cusize), local_84);
    write_u32(platform::rel(0x80C6_D180usize), local_70);
    write_u32(platform::rel(0x80C6_D184usize), local_74);
    write_u32(platform::rel(0x80C6_D188usize), local_78);
    write_u32(platform::rel(0x80C6_D15Cusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D18Cusize), result_20);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D15Cu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D150u32), local_74, local_70, local_84, local_80, local_7c);
    let global_80 = read_u32(platform::rel(0x80C5_B5D8usize));
    let global_81 = read_u32(platform::rel(0x80C5_B5DCusize));
    let global_82 = read_u32(platform::rel(0x80C5_B5E0usize));
    let global_83 = read_u32(platform::rel(0x80C5_B5E4usize));
    let global_84 = read_u32(platform::rel(0x80C5_B5E8usize));
    let global_85 = read_u32(platform::rel(0x80C5_B5ECusize));
    let global_86 = read_u32(platform::rel(0x80C5_B5F0usize));
    let global_87 = read_u32(platform::rel(0x80C5_B5F4usize));
    let global_88 = read_u32(platform::rel(0x80C5_B5F8usize));
    write_u32(stack + 0x44, global_80);
    write_u32(stack + 0x48, global_81);
    write_u32(stack + 0x4C, global_82);
    write_u32(stack + 0x50, global_83);
    write_u32(stack + 0x54, global_84);
    write_u32(stack + 0x58, global_85);
    write_u32(stack + 0x5C, global_86);
    write_u32(stack + 0x60, global_87);
    write_u32(stack + 0x64, global_88);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D1A0u32), platform::rel(0x80C5_B76Cu32), platform::rel(0x80C5_B5F0u32), global_87, global_86, global_85, global_84, global_83);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    write_u32(platform::rel(0x80C6_D1A0usize), platform::rel(0x80C5_B7F4u32));
    write_u32(platform::rel(0x80C6_D1ACusize), local_64);
    write_u32(platform::rel(0x80C6_D1B0usize), local_68);
    write_u32(platform::rel(0x80C6_D1B4usize), local_6c);
    write_u32(platform::rel(0x80C6_D1B8usize), local_58);
    write_u32(platform::rel(0x80C6_D1BCusize), local_5c);
    write_u32(platform::rel(0x80C6_D1C0usize), local_60);
    write_u32(platform::rel(0x80C6_D1C4usize), local_4c);
    write_u32(platform::rel(0x80C6_D1C8usize), local_50);
    write_u32(platform::rel(0x80C6_D1CCusize), local_54);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_D1A0u32), platform::rel(0x80C0_9CC0u32), platform::rel(0x80C6_D190u32), local_50, local_4c, local_60, local_5c, local_58);
    let global_89 = read_u32(platform::rel(0x80C5_B5FCusize));
    let global_90 = read_u32(platform::rel(0x80C5_B600usize));
    let global_91 = read_u32(platform::rel(0x80C5_B604usize));
    let global_92 = read_u32(platform::rel(0x80C5_B608usize));
    let global_93 = read_u32(platform::rel(0x80C5_B60Cusize));
    let global_94 = read_u32(platform::rel(0x80C5_B610usize));
    let global_95 = read_u32(platform::rel(0x80C5_B614usize));
    let global_96 = read_u32(platform::rel(0x80C5_B618usize));
    let global_97 = read_u32(platform::rel(0x80C5_B61Cusize));
    write_u32(stack + 0x20, global_89);
    write_u32(stack + 0x24, global_90);
    write_u32(stack + 0x28, global_91);
    write_u32(stack + 0x2C, global_92);
    write_u32(stack + 0x30, global_93);
    write_u32(stack + 0x34, global_94);
    write_u32(stack + 0x38, global_95);
    write_u32(stack + 0x3C, global_96);
    write_u32(stack + 0x40, global_97);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_9D80usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_25 = method_call(platform::rel(0x80C5_B614u32), global_96, global_95, global_94, global_93, global_92, global_91, global_90);
    call2(0x8015_F7C0, platform::rel(0x80C6_D1DCu32), platform::rel(0x80C5_B798u32));
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    write_u32(platform::rel(0x80C6_D1E8usize), local_40);
    write_u32(platform::rel(0x80C6_D1ECusize), local_44);
    write_u32(platform::rel(0x80C6_D1F0usize), local_48);
    write_u32(platform::rel(0x80C6_D1F4usize), local_34);
    write_u32(platform::rel(0x80C6_D1F8usize), local_38);
    write_u32(platform::rel(0x80C6_D1FCusize), local_3c);
    write_u32(platform::rel(0x80C6_D200usize), local_28);
    write_u32(platform::rel(0x80C6_D204usize), local_2c);
    write_u32(platform::rel(0x80C6_D208usize), local_30);
    write_u32(platform::rel(0x80C6_D1DCusize), platform::rel(0x80C5_B7C0u32));
    write_u32(platform::rel(0x80C6_D20Cusize), result_25);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_27 = method_call(platform::rel(0x80C6_D1DCu32), platform::rel(0x80C0_9D20u32), platform::rel(0x80C6_D1D0u32), local_2c, local_28, local_3c, local_38, local_34);
    result_27
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C09DF0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c09ed0_80c09df0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C0_9ED0usize), field_30);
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
/// - Address: `0x80C0A040` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c0a040(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C0A210` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c0a210(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0A2B0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn step_through_802dca98_80c0a2b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xEC4), platform::rel(0x80C0_05B0u32), 0x128, 2);
        call2(0x800A_8B10, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80C0A330` (`d_en_bossNP`), 28 bytes.
pub unsafe fn reset_4_80c0a330(this: usize) {
    write_u32(this + 4, 0);
    write_u32(this + 8, 0);
    write_u32(this, platform::rel(0x80C5_C01Cu32));
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C0A3B0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn destroy_80c0a3b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
            call2(0x802B_E7C0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0A470` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_80c3d730_80c0a470(this: usize) -> u32 {
    call1(platform::rel(0x80C3_D730usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_7478usize));
    let field_e9c = read_f32(this + 0xE9C);
    let global_2 = read_f32(platform::rel(0x80C5_7474usize));
    write_f32(this + 0x1124, fadds(f64::from(global), f64::from(field_e9c)));
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_3c = read_f32(pointer + 0x3C);
    write_f32(this + 0x1128, field_3c);
    write_f32(this + 0x112C, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_B86Cusize));
    write_f32(this + 0x1130, global_3);
    write_u8(this + 0x1134, 0);
    write_f32(this + 0x1138, global_2);
    write_f32(this + 0x113C, global_2);
    write_f32(this + 0x11AC, global_2);
    write_f32(this + 0x11B0, global_2);
    write_f32(this + 0x11B4, global_2);
    write_u8(this + 0x11B8, 0);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_A6F0usize), fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, pointer as u32, global_2, global);
    call1(platform::rel(0x80C0_A890usize), this as u32);
    call1(platform::rel(0x80C0_A910usize), this as u32);
    let object_1148 = read_u32(this + 0x1148) as usize;
    let field_120 = read_u32(this + 0x120);
    let field_ac = read_f32(object_1148 + 0xAC);
    let global_4 = read_f32(platform::rel(0x80C5_747Cusize));
    write_f32(this + 0xAC, field_ac);
    write_f32(this + 0xB4, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_B8DCusize));
    let global_6 = read_f32(platform::rel(0x80C5_B8D8usize));
    write_f32(this + 0x164, global_6);
    write_f32(this + 0x168, global_5);
    let global_7 = read_f32(platform::rel(0x80C5_B8E4usize));
    let global_8 = read_f32(platform::rel(0x80C5_B8E0usize));
    write_f32(this + 0x16C, global_8);
    write_f32(this + 0x170, global_7);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    1
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0A570` (`d_en_bossNP`), 380 bytes.
pub unsafe fn step_through_800df180_80c0a570(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C5_B90Cu32), platform::rel(0x80C5_B8F8u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_B90Cu32));
    write_u32(stack + 0x1C, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_B914u32));
    write_u32(stack + 0x14, result_5);
    write_u32(stack + 0x18, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C5_B91Cu32));
    write_u32(stack + 0xC, result_7);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_11 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_B924u32));
    write_u32(stack + 8, result_11);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_14 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_B934u32));
    write_u32(stack, result_14);
    write_u32(stack + 4, result_11);
    let result_15 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_15
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80C0AD60` (`d_en_bossNP`), 112 bytes.
pub unsafe fn call_slot_10_80c0ad60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_1128 = read_f32(this + 0x1128);
    write_f32(pointer + 0x5C, field_1128);
    let object_1140 = read_u32(this + 0x1140) as usize;
    let global = read_f32(platform::rel(0x80C5_B874usize));
    write_f32(object_1140 + 0x750, global);
    let object_1144 = read_u32(this + 0x1144) as usize;
    let global_2 = read_f32(platform::rel(0x80C5_B878usize));
    write_f32(object_1144 + 0x750, global_2);
    1
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C0AFD0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_800a8e10_80c0afd0(arg3: u32) -> u32 {
    call1(0x800A_8E10, arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0B000` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0b000() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C0B010` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c0b010() -> u32 {
    1
}

/// Calls `0x80C3DFE0`.
///
/// # Original (untabled)
/// - Address: `0x80C0B020` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_80c3dfe0_80c0b020(this: usize) -> u32 {
    call1(platform::rel(0x80C3_DFE0usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_B8DCusize));
    let global_2 = read_f32(platform::rel(0x80C5_B8D8usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C5_B8E4usize));
    let global_4 = read_f32(platform::rel(0x80C5_B8E0usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_B838u32)
}

/// Calls `0x80C3E030`.
///
/// # Original (untabled)
/// - Address: `0x80C0B080` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_80c3e030_80c0b080(this: usize) -> u32 {
    call1(platform::rel(0x80C3_E030usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_B8ECusize));
    let global_2 = read_f32(platform::rel(0x80C5_B8E8usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C5_B8F4usize));
    let global_4 = read_f32(platform::rel(0x80C5_B8F0usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_B838u32)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B0E0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c0b0e0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C5_B8DCusize));
    let global_2 = read_f32(platform::rel(0x80C5_B8D8usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C5_B8E4usize));
    let global_4 = read_f32(platform::rel(0x80C5_B8E0usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_B838u32)
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B180` (`d_en_bossNP`), 60 bytes.
pub unsafe fn step_through_80c0b510_80c0b180(this: usize) -> u32 {
    let result = call1(platform::rel(0x80C0_B510usize), this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let result_2 = call2(platform::rel(0x806E_EF90usize), result, field_348);
    write_u32(this + 0x770, 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B1C0` (`d_en_bossNP`), 240 bytes.
pub unsafe fn step_through_8005f900_80c0b1c0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_764 = read_u32(this + 0x764);
    let result = call1(0x8005_F900, field_764);
    let global = read_f32(platform::rel(0x80C5_7474usize));
    let global_2 = read_f32(platform::rel(0x80C5_74A4usize));
    write_u32(stack + 0xC, 0);
    write_u32(stack + 0x10, 0);
    let global_3 = read_u16(platform::rel(0x80C5_B8ACusize)) as i16 as u32;
    write_u16(stack + 0x14, 0x4000);
    let global_4 = read_u16(platform::rel(0x80C5_B8AAusize)) as i16 as u32;
    write_u16(stack + 0x16, 3);
    let global_5 = read_f32(platform::rel(0x80C5_B8B0usize));
    write_f32(stack + 0x18, global);
    let global_6 = read_u16(platform::rel(0x80C5_B8B8usize)) as i16 as u32;
    write_f32(stack + 0x20, global);
    let global_7 = read_u16(platform::rel(0x80C5_B8BAusize)) as i16 as u32;
    write_u16(stack + 0x1C, 0);
    let global_8 = read_f32(platform::rel(0x80C5_B8BCusize));
    write_u16(stack + 0x1E, 0);
    let global_9 = read_f32(platform::rel(0x80C5_B8B4usize));
    write_f32(stack + 0x24, global_2);
    write_u32(stack + 0x28, 0);
    let field_774 = read_f32(this + 0x774);
    write_f32(stack, field_774);
    let field_778 = read_f32(this + 0x778);
    write_f32(stack + 4, field_778);
    let field_77c = read_f32(this + 0x77C);
    write_f32(stack + 8, field_77c);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack + 0xC, field_348);
    write_u32(stack + 0x10, result.wrapping_add(0xAC));
    write_u16(stack + 0x14, global_3 as u16);
    write_u16(stack + 0x16, global_4 as u16);
    write_f32(stack + 0x18, global_5);
    write_u16(stack + 0x1C, global_6 as u16);
    write_u16(stack + 0x1E, global_7 as u16);
    write_f32(stack + 0x20, global_8);
    write_f32(stack + 0x24, global_9);
    write_u32(stack + 0x28, this as u32);
    let method_call = platform::guest_fn!(platform::rel(0x806E_ECA0usize), fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_2 = method_call(stack as u32, global_6, global_4, global_3, field_348, result.wrapping_add(0xAC), 0, global_8, global_5, field_77c);
    write_u32(this + 0x770, result_2);
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0B2B0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c0b2b0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_B894usize));
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B360` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c0b360(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method, object_5f8_2 as u32);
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
        let global = read_u16(platform::rel(0x80C5_B890usize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let global_2 = read_u16(platform::rel(0x80C5_B892usize)) as i16 as u32;
        chosen_3 = global_2;
    }
    chosen_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0B400` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c0b400() -> u32 {
    let global = read_u16(platform::rel(0x80C5_B888usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0B410` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c0b410() -> u32 {
    let global = read_u16(platform::rel(0x80C5_B88Ausize)) as i16 as u32;
    global
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C0B420` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c0b420(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_FF7Cu32));
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B610` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_8023a0b0_80c0b610(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_B958u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7474usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_74B0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_7474usize));
    let global_4 = read_f32(platform::rel(0x80C5_B848usize));
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xF0, global_3);
    let global_5 = read_f32(platform::rel(0x80C5_B84Cusize));
    write_f32(this + 0x114, -global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x528) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80C5_B838u32), global_4);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x55C) as usize;
    call1(method_3, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    let result_7 = call3(method_2, (this + 0x544) as u32, 0x4C7, 0);
    result_7
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C0B700` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c0b700(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x507, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0B720` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0b720() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0B730` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_8006cde0_80c0b730(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x52C) as usize;
    call1(method, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7474usize));
    let chosen: u32;
    if field_ec < global {
        let global_2 = read_u16(platform::rel(0x80C5_B850usize)) as i16 as u32;
        write_u32(stack, 0x4330_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7490usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7490usize) + 4)));
        write_u32(stack + 4, global_2 ^ 0x8000_0000);
        let global_4 = read_f32(platform::rel(0x80C5_7480usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let field_113c = read_f32(this + 0x113C);
        let field_b0 = read_f32(this + 0xB0);
        let chosen_2: u32;
        if field_b0 < fadds(f64::from((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32), f64::from(field_113c)) {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32) -> u32);
            let result_5 = method_call(this as u32, platform::rel(0x80C6_D268u32), global_2, field_b0, (f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32, fsubs(local_8, global_3));
            chosen_2 = result_5;
        } else {
            chosen_2 = platform::rel(0x80C5_0000u32);
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80C5_0000u32);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0B8F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0b8f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0BA50` (`d_en_bossNP`), 20 bytes.
pub unsafe fn do_nothing_80c0ba50() {
}

/// Calls `0x80C3F8E0`.
///
/// # Original (untabled)
/// - Address: `0x80C0BA60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c3f8e0_80c0ba60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_F8E0usize), arg3);
    result
}

/// Calls `0x800ACC20`.
///
/// # Original (untabled)
/// - Address: `0x80C0BA70` (`d_en_bossNP`), 80 bytes.
pub unsafe fn call_800acc20_80c0ba70(this: usize) -> u32 {
    call1(0x800A_CC20, this as u32);
    let field_1134 = u32::from(read_u8(this + 0x1134));
    let field_b0 = read_f32(this + 0xB0);
    let object_1140 = read_u32((((this as u32).wrapping_add((field_1134 as i8 as u32) << 2)).wrapping_add(0x1140)) as usize) as usize;
    let field_b0_2 = read_f32(object_1140 + 0xB0);
    write_f32(this + 0x1138, fsubs(f64::from(field_b0), f64::from(field_b0_2)));
    object_1140 as u32
}

/// Calls `0x800ACD60`.
///
/// # Original (untabled)
/// - Address: `0x80C0BAC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd60_80c0bac0(arg3: u32) -> u32 {
    let result = call1(0x800A_CD60, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0BAD0` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_800acd70_80c0bad0(arg3: u32) -> u32 {
    call1(0x800A_CD70, arg3);
    let result_2 = call1(platform::rel(0x80C0_B4E0usize), arg3);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0BB10` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_800ad9d0_80c0bb10(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_B898usize));
    write_f32(stack, global);
    write_f32(stack + 4, -global);
    call1(0x800A_D9D0, this as u32);
    let global_2 = read_f32(platform::rel(0x80C5_74C4usize));
    write_u32(this + 0x360, 1);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x11C, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_B8A0usize));
    write_f32(this + 0x114, -global_3);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_B440usize), fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    let object_1140 = read_u32((((this as u32).wrapping_add((result_2 as i8 as u32) << 2)).wrapping_add(0x1140)) as usize) as usize;
    let field_ac_3 = read_f32(object_1140 + 0xAC);
    write_f32(this + 0xAC4, field_ac_3);
    let chosen: u32;
    if field_ac_3 < field_ac_2 {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let local_8 = read_f32(((stack as u32).wrapping_add(chosen.rotate_left(2) & 0x3FC)) as usize);
    let local_8_2 = read_f32(((stack as u32).wrapping_add(chosen << 2)) as usize);
    write_u8(this + 0x348, chosen as u8);
    write_f32(this + 0xE8, local_8);
    write_f32(this + 0xF4, local_8_2);
    let global_4 = read_f32(platform::rel(0x80C5_B8A4usize));
    write_u32(stack + 0xC, fctiwz(global_4));
    let local_14 = read_u32(stack + 0xC);
    write_u16(this + 0x500, local_14 as u16);
    platform::rel(0x80C5_B838u32)
}

/// Calls `0x800ADAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C0BC00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800adaf0_80c0bc00(arg3: u32) -> u32 {
    let result = call1(0x800A_DAF0, arg3);
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0BC10` (`d_en_bossNP`), 656 bytes.
pub unsafe fn step_through_8006cd90_80c0bc10(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ac4 = read_f32(this + 0xAC4);
    let field_ac_2 = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x80C5_B89Cusize));
    if field_ac_2 <= fsubs(f64::from(field_ac4), f64::from(global)) {
        let global_2 = read_f32(platform::rel(0x80C5_B898usize));
        write_f32(this + 0xF4, global_2);
    } else {
        if field_ac_2 >= fadds(f64::from(field_ac4), f64::from(global)) {
            let global_3 = read_f32(platform::rel(0x80C5_B898usize));
            write_f32(this + 0xF4, -global_3);
        }
    }
    let field_1140 = read_u32(this + 0x1140);
    let method_call = platform::guest_fn!(platform::rel(0x8071_4660usize), fn(u32, f32, f32, f32) -> f32);
    let result_4 = method_call(field_1140, global, field_ac4, field_ac_2);
    let field_ac4_2 = read_f32(this + 0xAC4);
    let global_4 = read_f32(platform::rel(0x80C5_74C8usize));
    let field_ac_3 = read_f32(this + 0xAC);
    if field_ac_3 <= fsubs(f64::from(field_ac4_2), f64::from((f64::from(result_4) * f64::from(global_4)) as f32)) {
        write_f32(this + 0xAC, fsubs(f64::from(field_ac4_2), f64::from((f64::from(result_4) * f64::from(global_4)) as f32)));
    } else {
        if field_ac_3 >= fadds(f64::from(field_ac4_2), f64::from((f64::from(result_4) * f64::from(global_4)) as f32)) {
            write_f32(this + 0xAC, fadds(f64::from(field_ac4_2), f64::from((f64::from(result_4) * f64::from(global_4)) as f32)));
        }
    }
    let method_call = platform::guest_fn!(0x8007_2BC0, fn(u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x1EC) as u32, (f64::from(result_4) * f64::from(global_4)) as f32, field_ac4_2, field_ac_3);
    if result_5 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_7474usize));
        write_f32(this + 0xEC, global_5);
    }
    let field_e8 = read_f32(this + 0xE8);
    let global_6 = read_f32(platform::rel(0x80C5_7474usize));
    if field_e8 >= global_6 {
        write_u8(this + 0x348, 0);
    } else {
        write_u8(this + 0x348, 1);
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x570) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    method_call(this as u32, field_102, field_e8);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x544) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_3 + 0x548) as usize;
    let result_8 = call1(method_2, this as u32);
    let field_ac4_3 = read_f32(this + 0xAC4);
    if field_ac < field_ac4_3 {
        let field_ac_4 = read_f32(this + 0xAC);
        if field_ac_4 >= field_ac4_3 {
            let field_ac8 = read_u32(this + 0xAC8);
            write_u32(this + 0xAC8, field_ac8.wrapping_sub(1));
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_7 = read_u32(object_60_4 + 0x520) as usize;
            let method_call = platform::guest_fn!(method_7, fn(u32, u32, f32) -> u32);
            let result_9 = method_call(this as u32, field_ac8, field_ac4_3);
            let object_348 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x104, 0);
            write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_9)) as u16);
            let field_360 = read_u32(this + 0x360);
            if field_360 != 1 {
                if field_360 == 2 {
                    let chosen: u32;
                    if 1 != 0 {
                        let object_60_5 = read_u32(this + 0x60) as usize;
                        let method_8 = read_u32(object_60_5 + 0xD4) as usize;
                        let result_10 = call3(method_8, this as u32, platform::rel(0x80C6_D3E8u32), object_348);
                        chosen = result_10;
                    } else {
                        chosen = result_9;
                    }
                    return chosen;
                }
            } else {
                let field_500 = u32::from(read_u16(this + 0x500));
                if field_500 == 0 {
                    write_u32(this + 0x360, 2);
                    return result_9;
                }
            }
            return result_9;
        }
    }
    let field_ac4_4 = read_f32(this + 0xAC4);
    if field_ac > field_ac4_4 {
        let field_ac_5 = read_f32(this + 0xAC);
        if field_ac_5 <= field_ac4_4 {
            let field_ac8_2 = read_u32(this + 0xAC8);
            write_u32(this + 0xAC8, field_ac8_2.wrapping_sub(1));
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_10 = read_u32(object_60_6 + 0x520) as usize;
            let method_call = platform::guest_fn!(method_10, fn(u32, u32, f32) -> u32);
            let result_11 = method_call(this as u32, field_ac8_2, field_ac4_4);
            let object_348_2 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60_2 = u32::from(read_u8(object_348_2.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x104, 0);
            write_u16(this + 0x102, ((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_11)) as u16);
            let field_360_2 = read_u32(this + 0x360);
            if field_360_2 != 1 {
                if field_360_2 == 2 {
                    let chosen_2: u32;
                    if 1 != 0 {
                        let object_60_7 = read_u32(this + 0x60) as usize;
                        let method_11 = read_u32(object_60_7 + 0xD4) as usize;
                        let result_12 = call3(method_11, this as u32, platform::rel(0x80C6_D3E8u32), object_348_2);
                        chosen_2 = result_12;
                    } else {
                        chosen_2 = result_11;
                    }
                    return chosen_2;
                }
            } else {
                let field_500_2 = u32::from(read_u16(this + 0x500));
                if field_500_2 == 0 {
                    write_u32(this + 0x360, 2);
                    return result_11;
                }
            }
            return result_11;
        }
    }
    let field_ac4_5 = read_f32(this + 0xAC4);
    if field_ac <= field_ac4_5 {
        let field_ac_6 = read_f32(this + 0xAC);
        if field_ac_6 > field_ac4_5 {
            let field_ac8_3 = read_u32(this + 0xAC8);
            write_u32(this + 0xAC8, field_ac8_3.wrapping_sub(1));
            let object_60_8 = read_u32(this + 0x60) as usize;
            let method_9 = read_u32(object_60_8 + 0x520) as usize;
            let method_call = platform::guest_fn!(method_9, fn(u32, u32, f32) -> u32);
            let result_13 = method_call(this as u32, field_ac8_3, field_ac4_5);
            let object_348_3 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60_3 = u32::from(read_u8(object_348_3.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x104, 0);
            write_u16(this + 0x102, ((field_7fbd3e60_3 as i8 as u32).wrapping_mul(result_13)) as u16);
            let field_360_3 = read_u32(this + 0x360);
            if field_360_3 != 1 {
                if field_360_3 == 2 {
                    let chosen_3: u32;
                    if 1 != 0 {
                        let object_60_9 = read_u32(this + 0x60) as usize;
                        let method_3 = read_u32(object_60_9 + 0xD4) as usize;
                        let result_14 = call3(method_3, this as u32, platform::rel(0x80C6_D3E8u32), object_348_3);
                        chosen_3 = result_14;
                    } else {
                        chosen_3 = result_13;
                    }
                    return chosen_3;
                }
            } else {
                let field_500_3 = u32::from(read_u16(this + 0x500));
                if field_500_3 == 0 {
                    write_u32(this + 0x360, 2);
                    return result_13;
                }
            }
            return result_13;
        }
    }
    let field_ac4_6 = read_f32(this + 0xAC4);
    let chosen_4: u32;
    let chosen_5: u32;
    if field_ac >= field_ac4_6 {
        let field_ac_7 = read_f32(this + 0xAC);
        let chosen_6: u32;
        let chosen_7: u32;
        if field_ac_7 < field_ac4_6 {
            let field_ac8_4 = read_u32(this + 0xAC8);
            write_u32(this + 0xAC8, field_ac8_4.wrapping_sub(1));
            let object_60_10 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_10 + 0x520) as usize;
            let method_call = platform::guest_fn!(method_5, fn(u32, u32, f32) -> u32);
            let result_15 = method_call(this as u32, field_ac8_4, field_ac4_6);
            let object_348_4 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60_4 = u32::from(read_u8(object_348_4.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x104, 0);
            write_u16(this + 0x102, ((field_7fbd3e60_4 as i8 as u32).wrapping_mul(result_15)) as u16);
            chosen_6 = result_15;
            chosen_7 = 1;
        } else {
            chosen_6 = result_8;
            chosen_7 = 0;
        }
        chosen_4 = chosen_6;
        chosen_5 = chosen_7;
    } else {
        chosen_4 = result_8;
        chosen_5 = 0;
    }
    let field_360_4 = read_u32(this + 0x360);
    if field_360_4 != 1 {
        if field_360_4 == 2 {
            let chosen_8: u32;
            if chosen_5 != 0 {
                let object_60_11 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_11 + 0xD4) as usize;
                let result_16 = call2(method_6, this as u32, platform::rel(0x80C6_D3E8u32));
                chosen_8 = result_16;
            } else {
                chosen_8 = chosen_4;
            }
            return chosen_8;
        }
    } else {
        let field_500_4 = u32::from(read_u16(this + 0x500));
        if field_500_4 == 0 {
            write_u32(this + 0x360, 2);
            return chosen_4;
        }
    }
    chosen_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0BF00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0bf00() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0BF10` (`d_en_bossNP`), 340 bytes.
pub unsafe fn step_through_8006cd90_80c0bf10(this: usize) -> u32 {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_7474usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        let field_e8 = read_f32(this + 0xE8);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        write_f32(this + 0xE8, -field_e8);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x548) as usize;
    call1(method_3, this as u32);
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0xAC0, field_ac0.wrapping_sub(0x60) as u16);
    if ((field_ac0.wrapping_sub(0x60) as i16 as u32) as i32) < (0xE00u32 as i32) {
        write_u16(this + 0xAC0, 0xE00);
    }
    let field_e8_2 = read_f32(this + 0xE8);
    let field_11c = read_f32(this + 0x11C);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0_2) as u16);
    let chosen: u32;
    if field_e8_2.abs() < field_11c {
        let global_2 = read_f32(platform::rel(0x80C5_7474usize));
        write_f32(this + 0xE8, global_2);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
        let result_7 = method_call(this as u32, (this + 0xAC) as u32, field_e8_2.abs());
        write_u8(this + 0x348, result_7 as u8);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x520) as usize;
        let result_8 = call1(method_2, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as u16);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_3 + 0xD4) as usize;
        let result_9 = call3(method, this as u32, 0x8035_85C4, 0x8042_C1A0);
        chosen = result_9;
    } else {
        chosen = field_102;
    }
    chosen
}

/// Calls `0x80C3FB00`.
///
/// # Original (untabled)
/// - Address: `0x80C0C060` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c3fb00_80c0c060(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C3_FB00usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C070` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c070() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0C2B0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80c3fd90_80c0c2b0(this: usize) -> u32 {
    call1(platform::rel(0x80C3_FD90usize), this as u32);
    let result_2 = call1(platform::rel(0x80C0_B510usize), this as u32);
    call1(platform::rel(0x806E_EEF0usize), result_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x58C) as usize;
    let result_4 = call1(method, this as u32);
    result_4
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C0C300` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c0c300(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x4C6, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C320` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c320() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0C330` (`d_en_bossNP`), 372 bytes.
pub unsafe fn step_through_8006cde0_80c0c330(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x1C) as usize;
    call1(method_3, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_7474usize));
        write_f32(this + 0xEC, global);
        chosen = platform::rel(0x80C5_0000u32);
    } else {
        chosen = result_4;
    }
    let field_360 = read_u32(this + 0x360);
    let chosen_2: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
            let chosen_3: u32;
            if result_5 != 0 {
                let field_798 = read_u32(this + 0x798);
                write_u32(this + 0x798, field_798.wrapping_sub(1));
                let chosen_4: u32;
                if (field_798.wrapping_sub(1) as i32) > 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method = read_u32(object_60 + 0xD4) as usize;
                    let result_6 = call2(method, this as u32, 0x8035_82C4);
                    chosen_4 = result_6;
                } else {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                    let result_7 = call2(method_2, this as u32, 0x8035_8384);
                    chosen_4 = result_7;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = result_5;
            }
            return chosen_3;
        }
        chosen_2 = chosen;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x484) as usize;
        call1(method_4, this as u32);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0x4E4) as usize;
        call2(method_5, stack as u32, this as u32);
        let local_8 = read_f32(stack);
        write_f32(this + 0x774, local_8);
        let local_c = read_f32(stack + 4);
        write_f32(this + 0x778, local_c);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0x77C, local_10);
        let result_10 = call1(platform::rel(0x80C0_B510usize), this as u32);
        call2(platform::rel(0x806E_EE20usize), result_10, (this + 0x774) as u32);
        let result_12 = call1(0x800A_B700, this as u32);
        if result_12 != 0 {
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0x4E8) as usize;
            call1(method_6, this as u32);
            let global_2 = read_f32(platform::rel(0x80C5_7474usize));
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            let result_14 = method_call((this + 0x67C) as u32, 1, global_2);
            write_u32(this + 0x360, 2);
            return result_14;
        }
        chosen_2 = result_12;
    }
    chosen_2
}

/// Calls `0x80C40220`.
///
/// # Original (untabled)
/// - Address: `0x80C0C4B0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_80c40220_80c0c4b0(this: usize) -> u32 {
    call1(platform::rel(0x80C4_0220usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_74CCusize));
    write_f32(this + 0xB4, global);
    write_u32(this + 0x360, 1);
    platform::rel(0x80C5_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C4F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c4f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C6E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c6e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C9C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c9c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0C9D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0c9d0() {
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x80C0C9E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_80064f50_80c0c9e0(this: usize) -> u32 {
    write_u32(this + 0x274, 0);
    let result = call2(0x8006_4F50, this as u32, 0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0CA30` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_800ae500_80c0ca30(arg3: u32) -> u32 {
    call1(0x800A_E500, arg3);
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0CA70` (`d_en_bossNP`), 328 bytes.
pub unsafe fn step_through_800ae510_80c0ca70(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_E510, this as u32);
    let result_2 = call2(0x8016_2D50, 0x1E, 0);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let chosen_2: u32;
            if result_2 != 0 {
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32);
                let result_3 = method_call(result_2);
                let global = read_u16(platform::rel(0x80C5_B8D4usize)) as i16 as u32;
                write_u32(stack, 0x4330_0000);
                let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7490usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7490usize) + 4)));
                write_u32(stack + 4, global ^ 0x8000_0000);
                let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_2)) * f64::from(result_3)) as f32));
                let local_14 = read_u32(stack + 0xC);
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC10usize), fn(u32, u32, u32, f32, f32) -> u32);
                let result_4 = method_call(result_2, platform::rel(0x80C5_0000u32), global, result_3, global_2 as f32);
                let chosen_3: u32;
                if result_4 != 0 {
                    let global_3 = read_u16(platform::rel(0x80C5_B8D4usize)) as i16 as u32;
                    chosen_3 = global_3 & 0xFF;
                } else {
                    chosen_3 = local_14;
                }
                let object_1140 = read_u32(this + 0x1140) as usize;
                write_u8(object_1140 + 0x580, chosen_3 as u8);
                let object_1144 = read_u32(this + 0x1144) as usize;
                write_u8(object_1144 + 0x580, chosen_3 as u8);
                let object_1148 = read_u32(this + 0x1148) as usize;
                write_u8(object_1148 + 0x580, chosen_3 as u8);
                chosen_2 = object_1148 as u32;
            } else {
                chosen_2 = result_2;
            }
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_4: u32;
            if field_500 == 0 {
                let result_5 = call1(platform::rel(0x80C0_B520usize), this as u32);
                chosen_4 = result_5;
            } else {
                chosen_4 = chosen_2;
            }
            return chosen_4;
        }
        chosen = result_2;
    } else {
        let chosen_5: u32;
        if result_2 != 0 {
            let object_394 = read_u32(result_2.wrapping_add(0x394) as usize) as usize;
            let method_2 = read_u32(object_394 + 0x28) as usize;
            let result_6 = call1(method_2, result_2.wrapping_add(0x394));
            let vtable = read_u32(result_6 as usize) as usize;
            let method = read_u32(vtable + 0x14) as usize;
            let result_7 = call2(method, result_6, platform::rel(0x8082_BD84u32));
            if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
                let field_360_2 = read_u32(this + 0x360);
                write_u16(this + 0x500, 0x6E);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
            chosen_5 = result_7;
        } else {
            chosen_5 = result_2;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Calls `0x800AE660`.
///
/// # Original (untabled)
/// - Address: `0x80C0CC90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae660_80c0cc90(arg3: u32) -> u32 {
    let result = call1(0x800A_E660, arg3);
    result
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80C0CF30` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_360_80c0cf30(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Writes fixed values, starting at `+0x580`.
///
/// # Original (untabled)
/// - Address: `0x80C0CF40` (`d_en_bossNP`), 32 bytes.
pub unsafe fn reset_580_80c0cf40(this: usize) -> u32 {
    let object_1140 = read_u32(this + 0x1140) as usize;
    write_u8(object_1140 + 0x580, 0);
    let object_1144 = read_u32(this + 0x1144) as usize;
    write_u8(object_1144 + 0x580, 0);
    let object_1148 = read_u32(this + 0x1148) as usize;
    write_u8(object_1148 + 0x580, 0);
    object_1148 as u32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D1E0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d1e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_74F8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D1F0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d1f0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_74FCusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D200` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d200() -> f32 {
    let global = read_f32(platform::rel(0x80C5_74B0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D210` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d210() -> f32 {
    let global = read_f32(platform::rel(0x80C5_74B0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D220` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d220() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7500usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D230` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d230() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7498usize));
    global
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C0D240` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c0d240(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x4CE, 0);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0D260` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0d260() -> f32 {
    let global = read_f32(platform::rel(0x80C5_74F0usize));
    global
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0D270` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_8016d4b0_80c0d270(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x11BC) as u32) != 0 {
            if ((this + 0x11BC) as u32) != 0 {
                write_u32(this + 0x11BC, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x11BC) as u32, 0x8032_9958);
                if ((this + 0x11BC) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x11BC) as u32, 0);
                }
            }
        }
        if ((this + 0x1198) as u32) != 0 {
            call2(0x802B_E7C0, (this + 0x1198) as u32, 0);
        }
        if ((this + 0x117C) as u32) != 0 {
            if ((this + 0x117C) as u32) != 0 {
                call2(0x802B_E7C0, (this + 0x1188) as u32, 0xFFFF_FFFF);
                call2(0x802B_E7C0, (this + 0x117C) as u32, 0);
            }
        }
        call4(0x802D_CA98, (this + 0x114C) as u32, platform::rel(0x80C0_A350u32), 0x10, 3);
        if (this as u32) != 0 {
            call4(0x802D_CA98, (this + 0xEC4) as u32, platform::rel(0x80C0_05B0u32), 0x128, 2);
            call2(0x800A_8B10, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0E070` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c0e150_80c0e070(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C0_E150usize), field_30);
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
/// - Address: `0x80C0E2C0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c0e2c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0E650` (`d_en_bossNP`), 292 bytes.
pub unsafe fn step_through_80c42d70_80c0e650(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7664usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x80C5_7668usize));
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xEB8, field_ac);
    write_f32(this + 0xEBC, field_b0);
    write_f32(this + 0xEC0, field_b4);
    write_f32(this + 0xEC4, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(this + 0xEC8, fsubs(f64::from(field_b0), f64::from(global_2)));
    let method_call = platform::guest_fn!(platform::rel(0x80C4_2D70usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(global), f64::from(field_ac)), field_b4, field_b0, field_ac);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4D8) as usize;
    call1(method, this as u32);
    call1(platform::rel(0x80C0_E4C0usize), this as u32);
    let global_3 = read_f32(platform::rel(0x80C5_7678usize));
    let field_eb8 = read_f32(this + 0xEB8);
    let global_4 = read_f32(platform::rel(0x80C5_766Cusize));
    let global_5 = read_f32(platform::rel(0x80C5_7670usize));
    let global_6 = read_f32(platform::rel(0x80C5_7674usize));
    write_f32(this + 0x840, global_4);
    write_f32(this + 0x844, global_5);
    write_f32(this + 0xF8, global_6);
    write_u8(this + 0xED8, 0);
    write_u8(this + 0xED9, 0);
    write_u32(this + 0xEDC, 0);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_EB30usize), fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, fadds(f64::from(global_3), f64::from(field_eb8)), global_5, global_4);
    let field_ebc = read_f32(this + 0xEBC);
    let global_7 = read_f32(platform::rel(0x80C5_767Cusize));
    let object_ea0 = read_u32((((this as u32).wrapping_add((result_4 as i8 as u32) << 2)).wrapping_add(0xEA0)) as usize) as usize;
    let field_ac_2 = read_f32(object_ea0 + 0xAC);
    write_f32(this + 0xAC, field_ac_2);
    write_f32(this + 0xB0, fsubs(f64::from(field_ebc), f64::from(global_7)));
    let method_call = platform::guest_fn!(0x8007_57B0, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0xAC) as u32, (this + 0xED4) as u32, 0, 1, 0xFFFF_FFFF, field_ac_2);
    let global_8 = read_f32(platform::rel(0x80C5_7680usize));
    let field_ed4 = read_f32(this + 0xED4);
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_f32(this + 0xB0, fadds(f64::from(global_8), f64::from(field_ed4)));
    1
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C0E780` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800a8e10_80c0e780(arg3: u32) -> u32 {
    let result = call1(0x800A_8E10, arg3);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C0E790` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c0e790(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_D930u32));
    result
}

/// Calls `0x80C43900`.
///
/// # Original (untabled)
/// - Address: `0x80C0E8F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c43900_80c0e8f0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_3900usize), arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C0E900` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c0e900() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0E910` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_virtual_80c0e910(this: usize) -> u32 {
    write_u32(this + 0x848, 3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result = method_call(this as u32);
    let field_848 = read_u32(this + 0x848);
    write_f32(this + 0x114, result);
    let chosen: u32;
    if (field_848 as i32) > (1u32 as i32) {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let result_2 = call2(method, this as u32, 0x8035_8144);
        chosen = result_2;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        let result_3 = call2(method_3, this as u32, 0x8035_81C4);
        chosen = result_3;
    }
    chosen
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C0EA20` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_8006d090_80c0ea20(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_763Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7638usize));
    let global_3 = read_f32(platform::rel(0x80C5_7644usize));
    let global_4 = read_f32(platform::rel(0x80C5_7640usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_7590u32), platform::rel(0x80C5_7580u32), platform::rel(0x80C5_75A0u32), platform::rel(0x80C5_75F0u32), global, global_4, global_3);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C0EA70` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_8006d090_80c0ea70(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7694usize));
    let global_2 = read_f32(platform::rel(0x80C5_7690usize));
    let global_3 = read_f32(platform::rel(0x80C5_7698usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_75C0u32), platform::rel(0x80C5_75B0u32), platform::rel(0x80C5_75D8u32), global, global_2);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0EAB0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn step_through_80168400_80c0eab0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let global = read_f32(platform::rel(0x80C5_763Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7638usize));
    let global_3 = read_f32(platform::rel(0x80C5_7644usize));
    let global_4 = read_f32(platform::rel(0x80C5_7640usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C5_75F0u32)
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C0EB90` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c0eb90() -> f32 {
    let global = read_f32(platform::rel(0x80C5_765Cusize));
    global
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80C0EC60` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_500_80c0ec60(this: usize) {
    write_u16(this + 0x500, 0xA);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0EC70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0ec70() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C0EC80` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_slot_d4_80c0ec80(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_D5B0u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0ECB0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c0ecb0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_C628u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7690usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_768Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_7690usize));
    let global_4 = read_f32(platform::rel(0x80C5_76B8usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0x114, global_4);
    result_4
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0ED90` (`d_en_bossNP`), 176 bytes.
pub unsafe fn step_through_8006cde0_80c0ed90(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C4_3E90usize), this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7690usize));
        write_f32(this + 0xEC, global);
        call1(platform::rel(0x80C4_3EF0usize), this as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x24) as usize;
        call3(method_2, (this + 0x544) as u32, 0x50A, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_8 = call2(method_3, this as u32, platform::rel(0x80C6_D5F0u32));
        chosen = result_8;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0EFC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0efc0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0EFD0` (`d_en_bossNP`), 136 bytes.
pub unsafe fn step_through_8006cde0_80c0efd0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_7690usize));
        write_f32(this + 0xEC, global);
        chosen = platform::rel(0x80C5_0000u32);
    } else {
        chosen = result_4;
    }
    let field_500 = u32::from(read_u16(this + 0x500));
    let chosen_2: u32;
    if field_500 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x494) as usize;
        let result_5 = call1(method_2, this as u32);
        chosen_2 = result_5;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0F060` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_800ad4f0_80c0f060(this: usize) -> u32 {
    call1(0x800A_D4F0, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_EB30usize), fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_ac);
    let global = read_f32(platform::rel(0x80C5_7690usize));
    let object_ea0 = read_u32((((this as u32).wrapping_add((result_2 as i8 as u32) << 2)).wrapping_add(0xEA0)) as usize) as usize;
    write_f32(object_ea0 + 0x694, global);
    object_ea0 as u32
}

/// Calls `0x800AD710`.
///
/// # Original (untabled)
/// - Address: `0x80C0F0C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad710_80c0f0c0(arg3: u32) -> u32 {
    let result = call1(0x800A_D710, arg3);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80C0F370` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_28_80c0f370(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x510, 0);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C0F390` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c0f390(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x50E, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0F3B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0f3b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0F3C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0f3c0() {
}

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80C0F5C0` (`d_en_bossNP`), 136 bytes.
pub unsafe fn call_80096240_80c0f5c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_120 = read_u32(this + 0x120);
    write_u16(this + 0x500, 0xF0);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x80C5_7648usize));
    let global_2 = read_f32(platform::rel(0x80C5_76D4usize));
    write_f32(stack, global);
    write_f32(stack + 4, -global);
    let local_8 = read_f32(((stack as u32).wrapping_add(result.rotate_left(2) & 0x3FC)) as usize);
    write_u8(this + 0x348, result as u8);
    write_f32(this + 0x11C, global_2);
    write_f32(this + 0xF4, local_8);
    write_u8(this + 0xED9, 1);
    write_u32(this + 0x360, 1);
    result
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C0F650` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c0f650(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C0F950` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c0f950(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x4BA, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C0F970` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c0f970() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0FAF0` (`d_en_bossNP`), 652 bytes.
pub unsafe fn step_through_8023a0b0_80c0faf0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_754 = read_u32(this + 0x754) as usize;
    write_u32(stack + 0x10, 0x4330_0000);
    let field_c = read_u32(object_754 + 0xC);
    write_u32(stack + 0x18, 0x4330_0000);
    if field_c != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_c);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x80C5_7690usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_768Cusize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x644) as u32, global_2);
    }
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_4 = read_u32(vtable + 0xC) as usize;
    let result_5 = call1(method_4, object_5f8 as u32);
    let chosen: u32;
    if result_5 == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_3 = read_u32(vtable_2 + 0x10) as usize;
        let result_6 = call1(method_3, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_6 == 0 {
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
        let object_754_2 = read_u32(this + 0x754) as usize;
        let field_1c = read_f32(object_754_2 + 0x1C);
        let field_20 = read_f32(object_754_2 + 0x20);
        write_f32(stack + 8, field_1c);
        write_f32(stack + 0xC, field_20);
        chosen_3 = field_1c;
    } else {
        let object_754_3 = read_u32(this + 0x754) as usize;
        let field_2c = read_f32(object_754_3 + 0x2C);
        let field_30 = read_f32(object_754_3 + 0x30);
        write_f32(stack + 8, field_2c);
        write_f32(stack + 0xC, field_30);
        chosen_3 = field_2c;
    }
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_7 = method_call(this as u32, (this + 0xAC) as u32, chosen_3);
    write_u8(this + 0x348, result_7 as u8);
    let result_8 = call1(platform::rel(0x80C0_EBA0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_EB30usize), fn(u32, f32) -> u32);
    let result_9 = method_call(this as u32, field_ac);
    write_u32(stack + 0x14, result_8 ^ 0x8000_0000);
    let field_348 = u32::from(read_u8(this + 0x348));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
    write_u32(stack + 0x14, (result_9 as i8 as u32) ^ 0x8000_0000);
    write_u32(stack + 0x1C, (1u32.wrapping_sub(field_348 << 1)) ^ 0x8000_0000);
    let local_10 = read_f32(stack + 8);
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_4 = read_f32(platform::rel(0x80C5_7660usize));
    let field_ac_2 = read_f32(this + 0xAC);
    let field_ed0 = read_f32(this + 0xED0);
    if !((fadds(f64::from(field_ac_2), f64::from((f64::from((f64::from(fsubs(local_18, global_3)) * f64::from(local_10)) as f32) * f64::from(fsubs(local_20, global_3))) as f32))) < fadds(f64::from(field_ed0), f64::from((f64::from(global_4) * f64::from(fsubs(local_18_2, global_3))) as f32))) {
        write_u32(stack + 0x1C, ((result_9 as i8 as u32).wrapping_add(1)) ^ 0x8000_0000);
        let local_20_2 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        if !((fadds(f64::from(field_ac_2), f64::from((f64::from((f64::from(fsubs(local_18, global_3)) * f64::from(local_10)) as f32) * f64::from(fsubs(local_20, global_3))) as f32))) > fadds(f64::from(field_ed0), f64::from((f64::from(global_4) * f64::from(fsubs(local_20_2, global_3))) as f32))) {
            write_u32(stack + 0x1C, (result_9 as i8 as u32) ^ 0x8000_0000);
            let local_14 = read_f32(stack + 0xC);
            let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
            let local_20_3 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
            let global_6 = read_f32(platform::rel(0x80C5_7660usize));
            write_u32(stack + 0x14, result_8 ^ 0x8000_0000);
            let field_ed0_2 = read_f32(this + 0xED0);
            let local_18_3 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
            write_f32(this + 0xEC, local_14);
            let global_7 = read_f32(platform::rel(0x80C5_7654usize));
            let field_ac_3 = read_f32(this + 0xAC);
            write_f32(this + 0xE8, (f64::from(fsubs(f64::from(fadds(f64::from(global_7), f64::from(fadds(f64::from(field_ed0_2), f64::from((f64::from(global_6) * f64::from(fsubs(local_20_3, global_5))) as f32))))), f64::from(field_ac_3))) / f64::from(fsubs(local_18_3, global_5))) as f32);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0x528) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
            method_call(this as u32, field_348, result_9 as i8 as u32, fsubs(local_18_3, global_5), field_ac_3, global_7, field_ed0_2, (f64::from(global_6) * f64::from(fsubs(local_20_3, global_5))) as f32, global_5 as f32);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_2 + 0x55C) as usize;
            let result_11 = call1(method_6, this as u32);
            return result_11;
        }
    }
    let global_8 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
    write_u32(stack + 0x14, ((result_9 as i8 as u32).wrapping_add(1u32.wrapping_sub(field_348 << 1))) ^ 0x8000_0000);
    let global_9 = read_f32(platform::rel(0x80C5_7690usize));
    let local_18_4 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let chosen_4: f32;
    if fsubs(local_18_4, global_8) < global_9 {
        chosen_4 = global_9;
    } else {
        let global_10 = read_f32(platform::rel(0x80C5_769Cusize));
        let chosen_5: f32;
        if fsubs(local_18_4, global_8) > global_10 {
            chosen_5 = global_10;
        } else {
            chosen_5 = fsubs(local_18_4, global_8);
        }
        chosen_4 = chosen_5;
    }
    write_u32(stack + 0x24, fctiwz(chosen_4));
    let local_2c = read_u32(stack + 0x24);
    write_u32(stack + 0x1C, local_2c ^ 0x8000_0000);
    let local_14_2 = read_f32(stack + 0xC);
    let global_11 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
    let local_20_4 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_12 = read_f32(platform::rel(0x80C5_7660usize));
    write_u32(stack + 0x14, result_8 ^ 0x8000_0000);
    let field_ed0_3 = read_f32(this + 0xED0);
    let local_18_5 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(this + 0xEC, local_14_2);
    let global_13 = read_f32(platform::rel(0x80C5_7654usize));
    let field_ac_4 = read_f32(this + 0xAC);
    write_f32(this + 0xE8, (f64::from(fsubs(f64::from(fadds(f64::from(global_13), f64::from(fadds(f64::from(field_ed0_3), f64::from((f64::from(global_12) * f64::from(fsubs(local_20_4, global_11))) as f32))))), f64::from(field_ac_4))) / f64::from(fsubs(local_18_5, global_11))) as f32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_3 + 0x528) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_348, local_2c, fsubs(local_18_5, global_11), field_ac_4, global_13, field_ed0_3, (f64::from(global_12) * f64::from(fsubs(local_20_4, global_11))) as f32, global_11 as f32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_4 + 0x55C) as usize;
    let result_13 = call1(method_5, this as u32);
    result_13
}

/// Calls `0x80C44230`.
///
/// # Original (untabled)
/// - Address: `0x80C0FD80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c44230_80c0fd80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_4230usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0FD90` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c0fd90(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    let field_ec = read_f32(this + 0xEC);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x52C) as usize;
    call1(method_3, this as u32);
    call1(0x800A_A150, this as u32);
    call2(0x800A_A620, this as u32, 0x400);
    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let global = read_f32(platform::rel(0x80C5_7690usize));
    let chosen: u32;
    if field_ec > global {
        let field_ec_2 = read_f32(this + 0xEC);
        let chosen_2: u32;
        if field_ec_2 <= global {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
            let result_8 = method_call(this as u32, platform::rel(0x80C7_0504u32), global);
            chosen_2 = result_8;
        } else {
            chosen_2 = platform::rel(0x80C5_0000u32);
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80C5_0000u32);
    }
    chosen
}

/// Calls `0x800ABFD0`.
///
/// # Original (untabled)
/// - Address: `0x80C0FE60` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_800abfd0_80c0fe60(this: usize) -> u32 {
    let result = call1(0x800A_BFD0, this as u32);
    write_u8(this + 0xED9, 0);
    result
}

/// Writes fixed values, starting at `+0xED8`.
///
/// # Original (untabled)
/// - Address: `0x80C0FEA0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn reset_ed8_80c0fea0(this: usize) {
    write_u8(this + 0xED8, 0);
    write_u8(this + 0xED9, 0);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0FF00` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_800acc20_80c0ff00(this: usize) -> u32 {
    call1(0x800A_CC20, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_EB30usize), fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_ac);
    let global = read_f32(platform::rel(0x80C5_768Cusize));
    let object_ea0 = read_u32((((this as u32).wrapping_add((result_2 as i8 as u32) << 2)).wrapping_add(0xEA0)) as usize) as usize;
    write_f32(object_ea0 + 0x694, global);
    object_ea0 as u32
}

/// Calls `0x800ACD60`.
///
/// # Original (untabled)
/// - Address: `0x80C0FF60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd60_80c0ff60(arg3: u32) -> u32 {
    let result = call1(0x800A_CD60, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C0FF70` (`d_en_bossNP`), 444 bytes.
pub unsafe fn step_through_8006ef40_80c0ff70(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_4 = read_u32(object_604 + 0x1C) as usize;
    call1(method_4, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60 + 0x4B8) as usize;
    let method_call = platform::guest_fn!(method_5, fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let field_e0 = read_f32(this + 0xE0);
            let field_ab4 = read_f32(this + 0xAB4);
            let field_dc = read_f32(this + 0xDC);
            let field_ab0 = read_f32(this + 0xAB0);
            let field_e4 = read_f32(this + 0xE4);
            let field_ab8 = read_f32(this + 0xAB8);
            write_f32(this + 0xDC, fadds(f64::from(field_dc), f64::from(field_ab0)));
            write_f32(this + 0xE0, fadds(f64::from(field_e0), f64::from(field_ab4)));
            write_f32(this + 0xE4, fadds(f64::from(field_e4), f64::from(field_ab8)));
            if fadds(f64::from(field_e0), f64::from(field_ab4)) >= result_2 {
                write_f32(this + 0xDC, result_2);
                write_f32(this + 0xE0, result_2);
                write_f32(this + 0xE4, result_2);
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
                method_call(this as u32, platform::rel(0x80C6_D72Cu32), result_2, field_e4, fadds(f64::from(field_e0), f64::from(field_ab4)), fadds(f64::from(field_dc), f64::from(field_ab0)), field_dc);
                let object_394 = read_u32(this + 0x394) as usize;
                let method_3 = read_u32(object_394 + 0x1C) as usize;
                call1(method_3, (this + 0x394) as u32);
            }
            let result_5 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
            let chosen: u32;
            if result_5 != 0 {
                let field_ec = read_f32(this + 0xEC);
                let global = read_f32(platform::rel(0x80C5_7690usize));
                if field_ec > global {
                    write_f32(this + 0xEC, global);
                }
                chosen = platform::rel(0x80C5_0000u32);
            } else {
                chosen = result_5;
            }
            return chosen;
        }
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_3 + 0x4C8) as usize;
        let result_6 = call1(method, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_aa4 = read_f32(this + 0xAA4);
            let field_aa8 = read_f32(this + 0xAA8);
            write_u32(stack + 4, result_6 ^ 0x8000_0000);
            let field_aac = read_f32(this + 0xAAC);
            write_u32(stack, 0x4330_0000);
            write_u32(stack + 0xC, result_6 ^ 0x8000_0000);
            let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
            write_u32(stack + 8, 0x4330_0000);
            let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
            let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
            write_u32(stack + 0x14, result_6 ^ 0x8000_0000);
            write_u32(stack + 0x10, 0x4330_0000);
            let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
            write_u32(this + 0x360, 2);
            write_f32(this + 0xAB0, (f64::from(fsubs(f64::from(result_2), f64::from(field_aa4))) / f64::from(fsubs(local_8, global_2))) as f32);
            write_f32(this + 0xAB4, (f64::from(fsubs(f64::from(result_2), f64::from(field_aa8))) / f64::from(fsubs(local_10, global_2))) as f32);
            write_f32(this + 0xAB8, (f64::from(fsubs(f64::from(result_2), f64::from(field_aac))) / f64::from(fsubs(local_18, global_2))) as f32);
            let method_call = platform::guest_fn!(0x8006_EF40, fn(u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
            let result_7 = method_call((this + 0x1EC) as u32, 0, fsubs(f64::from(result_2), f64::from(field_aac)), (f64::from(fsubs(f64::from(result_2), f64::from(field_aa8))) / f64::from(fsubs(local_10, global_2))) as f32, fsubs(f64::from(result_2), f64::from(field_aa8)), (f64::from(fsubs(f64::from(result_2), f64::from(field_aa4))) / f64::from(fsubs(local_8, global_2))) as f32, global_2 as f32, fsubs(f64::from(result_2), f64::from(field_aa4)));
            let chosen_2: u32;
            if result_7 != 0 {
                let field_ec_2 = read_f32(this + 0xEC);
                let global_3 = read_f32(platform::rel(0x80C5_7690usize));
                if field_ec_2 > global_3 {
                    write_f32(this + 0xEC, global_3);
                }
                chosen_2 = platform::rel(0x80C5_0000u32);
            } else {
                chosen_2 = result_7;
            }
            return chosen_2;
        }
    }
    let result_8 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let chosen_3: u32;
    if result_8 != 0 {
        let field_ec_3 = read_f32(this + 0xEC);
        let global_4 = read_f32(platform::rel(0x80C5_7690usize));
        if field_ec_3 > global_4 {
            write_f32(this + 0xEC, global_4);
        }
        chosen_3 = platform::rel(0x80C5_0000u32);
    } else {
        chosen_3 = result_8;
    }
    chosen_3
}

/// Calls `0x800ACF20`.
///
/// # Original (untabled)
/// - Address: `0x80C10130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acf20_80c10130(arg3: u32) -> u32 {
    let result = call1(0x800A_CF20, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C10140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c10140() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C10150` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_800ad000_80c10150(this: usize) -> u32 {
    call1(0x800A_D000, this as u32);
    let result_2 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let chosen: u32;
    if result_2 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x80C5_7690usize));
        if field_ec > global {
            write_f32(this + 0xEC, global);
        }
        chosen = platform::rel(0x80C5_0000u32);
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C101B0` (`d_en_bossNP`), 240 bytes.
pub unsafe fn step_through_8023a0b0_80c101b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    if (object_760 as u32) != 0 {
        let field_0 = read_u32(object_760);
        if field_0 != 0 {
            let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_0);
            write_u32(stack, result);
            call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
            let global = read_f32(platform::rel(0x80C5_769Cusize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
            let global_2 = read_f32(platform::rel(0x80C5_768Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x644) as u32, global_2);
        }
    }
    let global_3 = read_f32(platform::rel(0x80C5_7690usize));
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_5 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x520) as usize;
    let result_6 = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(this + 0x794, 1);
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_6)) as u16);
    let result_7 = call2(0x8008_C380, (this + 0x148) as u32, 0x8042_C1A0);
    write_u32(this + 0x360, 1);
    result_7
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C102E0` (`d_en_bossNP`), 332 bytes.
pub unsafe fn step_through_800ae510_80c102e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_E510, this as u32);
    let result_2 = call2(0x8016_2D50, 0x1E, 0);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let chosen_2: u32;
            if result_2 != 0 {
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32);
                let result_3 = method_call(result_2);
                write_u32(stack + 4, 0x80u32 ^ 0x8000_0000);
                write_u32(stack, 0x4330_0000);
                let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_76B0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_76B0usize) + 4)));
                let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global)) * f64::from(result_3)) as f32));
                let local_14 = read_u32(stack + 0xC);
                let method_call = platform::guest_fn!(platform::rel(0x806A_BC10usize), fn(u32, f32, f32) -> u32);
                let result_4 = method_call(result_2, result_3, global as f32);
                let chosen_3: u32;
                if result_4 != 0 {
                    chosen_3 = 0x80;
                } else {
                    chosen_3 = local_14;
                }
                let object_ea0 = read_u32(this + 0xEA0) as usize;
                write_u8(object_ea0 + 0x664, chosen_3 as u8);
                let object_ea4 = read_u32(this + 0xEA4) as usize;
                write_u8(object_ea4 + 0x664, chosen_3 as u8);
                let object_ea8 = read_u32(this + 0xEA8) as usize;
                write_u8(object_ea8 + 0x664, chosen_3 as u8);
                let object_eac = read_u32(this + 0xEAC) as usize;
                write_u8(object_eac + 0x664, chosen_3 as u8);
                let object_eb0 = read_u32(this + 0xEB0) as usize;
                write_u8(object_eb0 + 0x664, chosen_3 as u8);
                let object_eb4 = read_u32(this + 0xEB4) as usize;
                write_u8(object_eb4 + 0x664, chosen_3 as u8);
                chosen_2 = object_eb4 as u32;
            } else {
                chosen_2 = result_2;
            }
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_4: u32;
            if field_500 == 0 {
                let result_5 = call1(platform::rel(0x80C0_E7B0usize), this as u32);
                chosen_4 = result_5;
            } else {
                chosen_4 = chosen_2;
            }
            return chosen_4;
        }
        chosen = result_2;
    } else {
        let chosen_5: u32;
        if result_2 != 0 {
            let object_394 = read_u32(result_2.wrapping_add(0x394) as usize) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_6 = call1(method, result_2.wrapping_add(0x394));
            let vtable = read_u32(result_6 as usize) as usize;
            let method_2 = read_u32(vtable + 0x14) as usize;
            let result_7 = call2(method_2, result_6, platform::rel(0x8082_BD84u32));
            if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
                let field_360_2 = read_u32(this + 0x360);
                write_u16(this + 0x500, 0x6E);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
            chosen_5 = result_7;
        } else {
            chosen_5 = result_2;
        }
        chosen = chosen_5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C10430` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8006a4b0_80c10430(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(this + 0xEDC, 6);
    write_u16(this + 0x500, 0);
    let global = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 0xEC4) as u32);
    call4(0x8019_8C30, global, 0x57C, stack as u32, 0);
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x360, 1);
    write_u32(this + 0x120, field_120 | 8);
    field_120
}

/// Calls `0x800AE660`.
///
/// # Original (untabled)
/// - Address: `0x80C104B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae660_80c104b0(arg3: u32) -> u32 {
    let result = call1(0x800A_E660, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C104C0` (`d_en_bossNP`), 172 bytes.
pub unsafe fn step_through_80c0ebf0_80c104c0(this: usize) -> u32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 == 1 {
        call1(platform::rel(0x80C0_EBF0usize), this as u32);
        let field_edc = read_u32(this + 0xEDC);
        let chosen_2: u32;
        if field_edc != 0 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_3: u32;
            if field_500 == 0 {
                write_u32(this + 0xEDC, field_edc.wrapping_sub(1));
                let object_ea0 = read_u32((((this as u32).wrapping_add(field_edc.wrapping_sub(1) << 2)).wrapping_add(0xEA0)) as usize) as usize;
                let object_60 = read_u32(object_ea0 + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let result_2 = call2(method, object_ea0 as u32, platform::rel(0x8082_FBE0u32));
                write_u16(this + 0x500, 9);
                chosen_3 = result_2;
            } else {
                chosen_3 = field_edc;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = field_edc;
        }
        let field_edc_2 = read_u32(this + 0xEDC);
        let chosen_4: u32;
        if field_edc_2 == 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let result_3 = call2(method_2, this as u32, platform::rel(0x80C6_D8F0u32));
            chosen_4 = result_3;
        } else {
            chosen_4 = chosen_2;
        }
        chosen = chosen_4;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Writes fixed values, starting at `+0x664`.
///
/// # Original (untabled)
/// - Address: `0x80C105D0` (`d_en_bossNP`), 56 bytes.
pub unsafe fn reset_664_80c105d0(this: usize) -> u32 {
    let object_ea0 = read_u32(this + 0xEA0) as usize;
    write_u8(object_ea0 + 0x664, 0);
    let object_ea4 = read_u32(this + 0xEA4) as usize;
    write_u8(object_ea4 + 0x664, 0);
    let object_ea8 = read_u32(this + 0xEA8) as usize;
    write_u8(object_ea8 + 0x664, 0);
    let object_eac = read_u32(this + 0xEAC) as usize;
    write_u8(object_eac + 0x664, 0);
    let object_eb0 = read_u32(this + 0xEB0) as usize;
    write_u8(object_eb0 + 0x664, 0);
    let object_eb4 = read_u32(this + 0xEB4) as usize;
    write_u8(object_eb4 + 0x664, 0);
    object_eb4 as u32
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80C10980` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_500_80c10980(this: usize) {
    write_u16(this + 0x500, 0x82);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C10990` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c10990() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C109F0` (`d_en_bossNP`), 92 bytes.
pub unsafe fn step_through_801690e0_80c109f0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_76F4usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x644) as u32, global);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x24) as usize;
        let result_2 = call3(method, (this + 0x544) as u32, 0x576, 0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C10A50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c10a50(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x509, 0);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10A70` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10a70() -> f32 {
    let global = read_f32(platform::rel(0x80C5_76F8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10A80` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10a80() -> f32 {
    let global = read_f32(platform::rel(0x80C5_76FCusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10A90` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10a90() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7700usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10AA0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10aa0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_768Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10AB0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10ab0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_768Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10AC0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10ac0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_76A4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C10AD0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c10ad0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7700usize));
    global
}

/// Calls the virtual method in slot `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x80C10AE0` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_slot_4a4_80c10ae0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4A4) as usize;
    let result = call1(method, this as u32);
    ((result as i16 as u32) as i32 >> 1) as u32
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C10B20` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c10b20() -> u32 {
    0
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C10B30` (`d_en_bossNP`), 160 bytes.
pub unsafe fn step_through_8016d4b0_80c10b30(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xEE0) as u32) != 0 {
            if ((this + 0xEE0) as u32) != 0 {
                write_u32(this + 0xEE0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0xEE0) as u32, 0x8032_9958);
                if ((this + 0xEE0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0xEE0) as u32, 0);
                }
            }
        }
        if (this as u32) != 0 {
            call2(0x800A_8B10, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C11990` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c11a70_80c11990(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C1_1A70usize), field_30);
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
/// - Address: `0x80C11BE0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c11be0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C11D20` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c11d20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C12220` (`d_en_bossNP`), 44 bytes.
pub unsafe fn forward_to_800a8e10_80c12220(arg3: u32) -> u32 {
    let result = call1(0x800A_8E10, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80C12250` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80c12250(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x80C46D10`.
///
/// # Original (untabled)
/// - Address: `0x80C12260` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_80c46d10_80c12260(arg3: u32) -> u32 {
    call1(platform::rel(0x80C4_6D10usize), arg3);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12290` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8008c330_80c12290(this: usize) -> u32 {
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0x380, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    write_f32(this + 0x114, result_2);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    let result_3 = call2(method, this as u32, platform::rel(0x80C6_DA2Cu32));
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12300` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_virtual_80c12300(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4B4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    write_f32(this + 0x114, result);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, platform::rel(0x80C6_DA2Cu32));
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C123D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c123d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_D31Cusize));
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12420` (`d_en_bossNP`), 60 bytes.
pub unsafe fn step_through_80197e30_80c12420(arg3: u32) -> u32 {
    call2(0x8019_7E30, arg3.wrapping_add(0x544), 0x52C);
    let result_2 = call1(0x800A_9F70, arg3);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12460` (`d_en_bossNP`), 60 bytes.
pub unsafe fn step_through_800ae420_80c12460(this: usize) -> u32 {
    call1(0x800A_E420, this as u32);
    write_u8(this + 0x1110, 1);
    let result_2 = call1(0x8008_C380, (this + 0x148) as u32);
    result_2
}

/// Calls `0x800AE500`.
///
/// # Original (untabled)
/// - Address: `0x80C12540` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae500_80c12540(arg3: u32) -> u32 {
    let result = call1(0x800A_E500, arg3);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C125E0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c125e0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_D9ECu32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C12600` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c12600() {
}

/// Writes fixed values, starting at `+0x1110`.
///
/// # Original (untabled)
/// - Address: `0x80C12610` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_1110_80c12610(this: usize) {
    write_u8(this + 0x1110, 1);
}

/// Calls `0x800AE510`.
///
/// # Original (untabled)
/// - Address: `0x80C12620` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae510_80c12620(arg3: u32) -> u32 {
    let result = call1(0x800A_E510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C12630` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c12630() {
}

/// Calls `0x800ABC30`.
///
/// # Original (untabled)
/// - Address: `0x80C12640` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_800abc30_80c12640(this: usize) -> u32 {
    let result = call1(0x800A_BC30, this as u32);
    write_u8(this + 0x1110, 0);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12680` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_80096240_80c12680(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_2 as u8);
    let field_7fbd3e60 = u32::from(read_u8(((result_2 & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    let global = read_u16(platform::rel(0x80C5_D37Eusize)) as i16 as u32;
    let global_2 = read_u16(platform::rel(0x80C5_D380usize)) as i16 as u32;
    write_u16(stack, ((field_7fbd3e60 as i8 as u32).wrapping_mul(global)) as u16);
    let result_3 = call4(platform::rel(0x80C1_2790usize), (this + 0x102) as u32, stack as u32, global_2, field_7fbd3e60 as i8 as u32);
    write_u16(this + 0x102, result_3 as u16);
    let local_8 = read_u16(stack) as i16 as u32;
    call2(0x8006_CDE0, this as u32, local_8);
    call1(0x8009_55F0, this as u32);
    let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_6 != 0 {
        let global_3 = read_f32(platform::rel(0x80C5_7770usize));
        write_f32(this + 0xEC, global_3);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let chosen_2: u32;
        if ((((result_3 as i16 as u32).wrapping_sub(local_8)).leading_zeros()) >> 5) != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let result_8 = call2(method, this as u32, platform::rel(0x80C6_DA6Cu32));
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

/// Calls `0x800ABCD0`.
///
/// # Original (untabled)
/// - Address: `0x80C12810` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abcd0_80c12810(arg3: u32) -> u32 {
    let result = call1(0x800A_BCD0, arg3);
    result
}

/// Calls `0x800ABDB0`.
///
/// # Original (untabled)
/// - Address: `0x80C12820` (`d_en_bossNP`), 92 bytes.
pub unsafe fn call_800abdb0_80c12820(this: usize) -> u32 {
    call1(0x800A_BDB0, this as u32);
    let field_1108 = read_u32(this + 0x1108);
    let global = read_f32(platform::rel(0x80C5_D3B0usize));
    let object_10f4 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let field_b4 = read_f32(object_10f4 + 0xB4);
    write_u8(this + 0x1110, 1);
    write_f32(this + 0xB4, fadds(f64::from(global), f64::from(field_b4)));
    object_10f4 as u32
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12880` (`d_en_bossNP`), 176 bytes.
pub unsafe fn step_through_8006cde0_80c12880(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method_2 = read_u32(object_604 + 0x1C) as usize;
    call1(method_2, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x52C) as usize;
    call1(method_3, this as u32);
    let field_1108 = read_u32(this + 0x1108);
    let field_b0 = read_f32(this + 0xB0);
    let field_d4 = read_f32(this + 0xD4);
    let object_10f4 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let field_b0_2 = read_f32(object_10f4 + 0xB0);
    let chosen: u32;
    if fadds(f64::from(field_b0), f64::from(field_d4)) >= field_b0_2 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result_6 = method_call(this as u32, platform::rel(0x80C6_DAACu32), fadds(f64::from(field_b0), f64::from(field_d4)));
        chosen = result_6;
    } else {
        chosen = object_10f4 as u32;
    }
    chosen
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C12930` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c12930(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12940` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c12940(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2A4u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7770usize));
    let global_2 = read_f32(platform::rel(0x80C5_777Cusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    let field_1108 = read_u32(this + 0x1108);
    let global_3 = read_f32(platform::rel(0x80C5_D324usize));
    write_f32(this + 0xEC, global_3);
    let object_10f4 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let global_4 = read_f32(platform::rel(0x80C5_D3B0usize));
    let field_b4 = read_f32(object_10f4 + 0xB4);
    write_u8(this + 0x1110, 1);
    write_f32(this + 0xB4, fadds(f64::from(global_4), f64::from(field_b4)));
    let object_10f4_2 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let field_b4_2 = read_f32(object_10f4_2 + 0xB4);
    let field_b0 = read_f32(object_10f4_2 + 0xB0);
    let field_ac = read_f32(object_10f4_2 + 0xAC);
    write_f32(stack + 4, field_ac);
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4_2);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80C5_D2B0u32), 0, (stack + 4) as u32, 0, 0, object_10f4_2 as u32, field_b0, field_ac);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x52B, 0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x24) as usize;
    let result_5 = call3(method_2, (this + 0x544) as u32, 0x45F, 0);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C12B40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c12b40() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12B50` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_800b2ed0_80c12b50(this: usize) -> u32 {
    let global = read_u32(platform::rel(0x80C5_D32Cusize));
    let global_2 = read_u32(platform::rel(0x80C5_D328usize));
    let result = call2(0x800B_2ED0, global.wrapping_add(1), platform::rel(0x80C5_D318u32));
    let field_794 = read_u32(this + 0x794);
    write_u16(this + 0x500, global_2.wrapping_add(result) as u16);
    write_u32(this + 0x794, field_794 & 0xFFFF_FFFC);
    let result_2 = call1(0x8008_C380, (this + 0x148) as u32);
    write_u8(this + 0x1110, 1);
    result_2
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C12BC0` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_slot_d4_80c12bc0(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_DB2Cu32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C12BF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c12bf0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12ED0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_80169020_80c12ed0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_2 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, platform::rel(0x80C6_DB6Cu32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C12F40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c12f40() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C12F50` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8023a0b0_80c12f50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2CCu32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7770usize));
    let global_2 = read_f32(platform::rel(0x80C5_777Cusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u8(this + 0x1110, 1);
    let global_3 = read_u32(platform::rel(0x80C5_D334usize));
    let global_4 = read_u32(platform::rel(0x80C5_D330usize));
    let result_3 = call2(0x800B_2ED0, global_3.wrapping_add(1), platform::rel(0x80C5_D318u32));
    write_u16(this + 0x500, global_4.wrapping_add(result_3) as u16);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C130A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c130a0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C130B0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8023a0b0_80c130b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2D8u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7770usize));
    let global_2 = read_f32(platform::rel(0x80C5_777Cusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u8(this + 0x1110, 1);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C13120` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_80169020_80c13120(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_2 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, platform::rel(0x80C6_DAECu32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C13190` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c13190() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C131A0` (`d_en_bossNP`), 164 bytes.
pub unsafe fn step_through_8023a0b0_80c131a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2E4u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_777Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7770usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global_2, global);
    let global_3 = read_f32(platform::rel(0x80C5_7770usize));
    let global_4 = read_u32(platform::rel(0x80C5_D340usize));
    write_u16(this + 0x500, global_4 as u16);
    write_f32(this + 0xEC, global_3);
    write_u8(this + 0x1110, 1);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_3 = call3(method, (this + 0x544) as u32, 0x460, 0);
    result_3
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C13250` (`d_en_bossNP`), 212 bytes.
pub unsafe fn step_through_8006cde0_80c13250(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_1108 = read_u32(this + 0x1108);
    let global = read_f32(platform::rel(0x80C5_7780usize));
    let field_d4 = read_f32(this + 0xD4);
    let object_10f4 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let global_2 = read_f32(platform::rel(0x80C5_D344usize));
    let field_b0 = read_f32(object_10f4 + 0xB0);
    let field_b0_2 = read_f32(this + 0xB0);
    let chosen: f32;
    if field_b0_2 < fadds(f64::from(global_2), f64::from(fsubs(f64::from(field_b0), f64::from((f64::from(global) * f64::from(field_d4)) as f32)))) {
        chosen = fadds(f64::from(global_2), f64::from(fsubs(f64::from(field_b0), f64::from((f64::from(global) * f64::from(field_d4)) as f32))));
    } else {
        chosen = field_b0_2;
    }
    let field_500 = u32::from(read_u16(this + 0x500));
    write_f32(this + 0xB0, chosen);
    let chosen_2: u32;
    if field_500 == 0 {
        let method_call = platform::guest_fn!(0x8016_9020, fn(u32, u32, f32, f32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, platform::rel(0x80C5_D318u32), fsubs(f64::from(field_b0), f64::from((f64::from(global) * f64::from(field_d4)) as f32)), (f64::from(global) * f64::from(field_d4)) as f32, field_b0_2);
        let chosen_3: u32;
        if result_4 != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0xD4) as usize;
            let result_5 = call2(method_2, this as u32, platform::rel(0x80C6_DC2Cu32));
            chosen_3 = result_5;
        } else {
            chosen_3 = result_4;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = object_10f4 as u32;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C13330` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c13330() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C13340` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8023a0b0_80c13340(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2F0u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_777Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7770usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global_2, global);
    let global_3 = read_f32(platform::rel(0x80C5_7770usize));
    write_f32(this + 0xEC, global_3);
    let field_10f0 = read_f32(this + 0x10F0);
    let global_4 = read_f32(platform::rel(0x80C5_D348usize));
    write_f32(this + 0xF8, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_D38Cusize));
    write_u8(this + 0x1110, 1);
    write_f32(this + 0xB4, fadds(f64::from(field_10f0), f64::from(global_5)));
    platform::rel(0x80C5_D318u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C13620` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c13620() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C13630` (`d_en_bossNP`), 256 bytes.
pub unsafe fn step_through_8023a0b0_80c13630(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D30Cu32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_777Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7770usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global_2, global);
    let global_3 = read_f32(platform::rel(0x80C5_7770usize));
    write_f32(this + 0xEC, global_3);
    write_u16(this + 0x104, 0);
    let global_4 = read_u32(0x8042_A008);
    call5(0x800D_8C60, global_4, 0, 1, 0, 0);
    call1(platform::rel(0x80C4_7340usize), this as u32);
    write_u8(this + 0x1110, 0);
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
    let global_5 = read_u32(platform::rel(0x80C5_D350usize));
    write_u16(this + 0x500, global_5 as u16);
    platform::rel(0x80C5_D318u32)
}

/// Calls `0x800AC0A0`.
///
/// # Original (untabled)
/// - Address: `0x80C137D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac0a0_80c137d0(arg3: u32) -> u32 {
    let result = call1(0x800A_C0A0, arg3);
    result
}

/// Calls `0x800ACC20`.
///
/// # Original (untabled)
/// - Address: `0x80C137E0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_800acc20_80c137e0(this: usize) -> u32 {
    call1(0x800A_CC20, this as u32);
    let field_10f0 = read_f32(this + 0x10F0);
    let global = read_f32(platform::rel(0x80C5_D38Cusize));
    write_f32(this + 0xB4, fadds(f64::from(field_10f0), f64::from(global)));
    platform::rel(0x80C5_D318u32)
}

/// Calls `0x800ACD70`.
///
/// # Original (untabled)
/// - Address: `0x80C13830` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd70_80c13830(arg3: u32) -> u32 {
    let result = call1(0x800A_CD70, arg3);
    result
}

/// Calls `0x800ACD60`.
///
/// # Original (untabled)
/// - Address: `0x80C13840` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd60_80c13840(arg3: u32) -> u32 {
    let result = call1(0x800A_CD60, arg3);
    result
}

/// Calls `0x800ACF20`.
///
/// # Original (untabled)
/// - Address: `0x80C13850` (`d_en_bossNP`), 76 bytes.
pub unsafe fn call_800acf20_80c13850(this: usize) -> u32 {
    call1(0x800A_CF20, this as u32);
    let field_10f0 = read_f32(this + 0x10F0);
    let global = read_f32(platform::rel(0x80C5_D38Cusize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0xB4, fadds(f64::from(field_10f0), f64::from(global)));
    platform::rel(0x80C5_D318u32)
}

/// Calls `0x800AD000`.
///
/// # Original (untabled)
/// - Address: `0x80C138A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad000_80c138a0(arg3: u32) -> u32 {
    let result = call1(0x800A_D000, arg3);
    result
}

/// Calls `0x800ACFF0`.
///
/// # Original (untabled)
/// - Address: `0x80C138B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acff0_80c138b0(arg3: u32) -> u32 {
    let result = call1(0x800A_CFF0, arg3);
    result
}

/// Calls `0x800AD4F0`.
///
/// # Original (untabled)
/// - Address: `0x80C138C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad4f0_80c138c0(arg3: u32) -> u32 {
    let result = call1(0x800A_D4F0, arg3);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80C13B50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_28_80c13b50(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x510, 0);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C13B70` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c13b70(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x50E, 0);
    result
}

/// Calls `0x800AD710`.
///
/// # Original (untabled)
/// - Address: `0x80C13B90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ad710_80c13b90(arg3: u32) -> u32 {
    let result = call1(0x800A_D710, arg3);
    result
}

/// Calls `0x80064740`.
///
/// # Original (untabled)
/// - Address: `0x80C13BA0` (`d_en_bossNP`), 196 bytes.
pub unsafe fn call_80064740_80c13ba0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4740, this as u32, stack as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_ac_2 = read_f32(result.wrapping_add(0xAC) as usize);
    let chosen: u32;
    if field_ac >= field_ac_2 {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let global = read_f32(platform::rel(0x80C5_77A0usize));
    let field_7fbd3e60 = u32::from(read_u8(chosen.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack + 8, 0x4330_0000);
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let field_120 = read_u32(this + 0x120);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7788usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7788usize) + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u8(this + 0x348, chosen as u8);
    write_f32(this + 0x11C, global);
    let global_3 = read_f32(platform::rel(0x80C5_D358usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0xF4, (f64::from(fsubs(local_10, global_2)) * f64::from(global_3)) as f32);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    write_u8(this + 0x1110, 0);
    let global_4 = read_u32(platform::rel(0x80C5_D35Cusize));
    write_u16(this + 0x500, global_4 as u16);
    0
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C13F10` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c13f10(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Stores 2 fields, starting at `+0x11C`.
///
/// # Original (untabled)
/// - Address: `0x80C13F20` (`d_en_bossNP`), 24 bytes.
pub unsafe fn copy_into_11c_80c13f20(this: usize) {
    let global = read_f32(platform::rel(0x80C5_7770usize));
    write_f32(this + 0x11C, global);
    write_u8(this + 0x1110, 0);
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C13F40` (`d_en_bossNP`), 508 bytes.
pub unsafe fn step_through_8006cde0_80c13f40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CDE0, this as u32);
    let field_1108 = read_u32(this + 0x1108);
    let global = read_f32(platform::rel(0x80C5_D360usize));
    let object_10f4 = read_u32((((this as u32).wrapping_add(field_1108 << 2)).wrapping_add(0x10F4)) as usize) as usize;
    let field_ac = read_f32(object_10f4 + 0xAC);
    write_f32(stack, field_ac);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(u32, u32, u32, f32) -> f32);
    let result_2 = method_call((this + 0xAC) as u32, stack as u32, object_10f4 as u32, global);
    write_f32(this + 0xAC, result_2);
    let result_3 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_3 != 0 {
        let global_2 = read_f32(platform::rel(0x80C5_7770usize));
        write_f32(this + 0xEC, global_2);
    }
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    let global_3 = read_u16(platform::rel(0x80C5_D36Cusize)) as i16 as u32;
    let global_4 = read_u16(platform::rel(0x80C5_D36Eusize)) as i16 as u32;
    let chosen: u32;
    if ((field_ac0.wrapping_add(global_3) as i16 as u32) as i32) < (global_4 as i32) {
        chosen = global_4;
    } else {
        chosen = field_ac0.wrapping_add(global_3) as i16 as u32;
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0xAC0, chosen as u16);
    write_u16(this + 0x102, ((chosen as i16 as u32).wrapping_add(field_102)) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x544) as usize;
    call2(method_3, this as u32, chosen as i16 as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x548) as usize;
    call1(method_4, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_3 + 0x570) as usize;
    call1(method_5, this as u32);
    let local_8 = read_f32(stack);
    let field_ac_2 = read_f32(this + 0xAC);
    let global_5 = read_f32(platform::rel(0x80C5_D364usize));
    let chosen_2: u32;
    if (fsubs(f64::from(local_8), f64::from(field_ac_2))).abs() <= global_5 {
        let global_6 = read_f32(platform::rel(0x80C5_7770usize));
        write_f32(this + 0xE8, global_6);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32, f32) -> u32);
        let result_7 = method_call(this as u32, (this + 0xAC) as u32, (fsubs(f64::from(local_8), f64::from(field_ac_2))).abs(), local_8);
        write_u8(this + 0x348, result_7 as u8);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_4 + 0x520) as usize;
        let result_8 = call1(method, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let chosen_3: u32;
        if (field_102_2 as i32) < (0x7FFFu32.wrapping_sub(field_ac0_2) as i32) {
            if (field_102_2 as i32) > ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as i32) {
                return (field_7fbd3e60 as i8 as u32).wrapping_mul(result_8);
            }
            if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as i32) > (field_ac0_2.wrapping_add(field_102_2) as i32) {
                return (field_7fbd3e60 as i8 as u32).wrapping_mul(result_8);
            }
            write_u16(this + 0x102, (((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as u16);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0xD4) as usize;
            let result_9 = call4(method_6, this as u32, platform::rel(0x80C6_DD6Cu32), field_ac0_2, field_102_2);
            chosen_3 = result_9;
        } else {
            if (field_102_2 as i32) > ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as i32) {
                if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as i32) < (0x8000u32 as i32) {
                    return 0x0001_0000;
                }
                if ((((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as i32) > (field_ac0_2.wrapping_add(field_102_2) as i32) {
                    return 0x0001_0000;
                }
            }
            write_u16(this + 0x102, (((field_7fbd3e60 as i8 as u32).wrapping_mul(result_8)) as i16 as u32) as u16);
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_6 + 0xD4) as usize;
            let result_10 = call4(method_2, this as u32, platform::rel(0x80C6_DD6Cu32), field_ac0_2, field_102_2);
            chosen_3 = result_10;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = platform::rel(0x80C5_D318u32);
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C14140` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c14140() {
}

/// Calls `0x800ADCE0`.
///
/// # Original (untabled)
/// - Address: `0x80C14150` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_800adce0_80c14150(this: usize) -> u32 {
    call1(0x800A_DCE0, this as u32);
    write_u8(this + 0x1110, 0);
    let global = read_u32(platform::rel(0x80C5_D354usize));
    write_u16(this + 0x500, global as u16);
    platform::rel(0x80C5_D318u32)
}

/// Calls `0x800ADE40`.
///
/// # Original (untabled)
/// - Address: `0x80C14310` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ade40_80c14310(arg3: u32) -> u32 {
    let result = call1(0x800A_DE40, arg3);
    result
}

/// Calls `0x80C47E20`.
///
/// # Original (untabled)
/// - Address: `0x80C14320` (`d_en_bossNP`), 112 bytes.
pub unsafe fn call_80c47e20_80c14320(this: usize) -> u32 {
    call1(platform::rel(0x80C4_7E20usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_77A4usize));
    write_f32(this + 0xB4, global);
    let global_2 = read_f32(platform::rel(0x80C5_D3A0usize));
    write_f32(this + 0xF8, global_2);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    write_u32(object_18 + 0x3D4, 1);
    write_u32(object_18 + 0x45C, 1);
    write_u8(this + 0x1110, 0);
    write_u16(this + 0x104, 0);
    write_u32(this + 0x360, 1);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C144B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c144b0() {
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C144C0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c144c0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x509, 0);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C144E0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c144e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_77B0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C144F0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c144f0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_777Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C14500` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c14500() -> f32 {
    let global = read_f32(platform::rel(0x80C5_777Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C14510` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c14510() -> f32 {
    let global = read_f32(platform::rel(0x80C5_77B4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C14520` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c14520() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7770usize));
    global
}

/// Calls the virtual method in slot `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x80C14530` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_slot_4a4_80c14530(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4A4) as usize;
    let result = call1(method, this as u32);
    ((result as i16 as u32) as i32 >> 1) as u32
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C14570` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c14570() -> u32 {
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C14580` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c14580() -> f32 {
    let global = read_f32(platform::rel(0x80C5_77B8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C14590` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c14590() -> f32 {
    let global = read_f32(platform::rel(0x80C5_77BCusize));
    global
}

/// Calls `0x800A9090`.
///
/// # Original (untabled)
/// - Address: `0x80C145A0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_800a9090_80c145a0(this: usize) -> u32 {
    let result = call1(0x800A_9090, this as u32);
    let chosen: u32;
    if result != 0 {
        let field_1110 = u32::from(read_u8(this + 0x1110));
        let chosen_2: u32;
        if field_1110 == 0 {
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

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C14600` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c14600(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x465, 0);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C14620` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_802dca98_80c14620(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0xFBC), platform::rel(0x80C0_05B0u32), 0x128, 1);
            call4(0x802D_CA98, arg3.wrapping_add(0xEA8), platform::rel(0x80C0_4CC0u32), 0x114, 1);
            call2(0x800A_8B10, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C15940` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c15a20_80c15940(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C1_5A20usize), field_30);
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
/// - Address: `0x80C15B90` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c15b90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C15CB0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c15cb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C163B0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_800a8e10_80c163b0(arg3: u32) -> u32 {
    call1(0x800A_8E10, arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C163E0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c163e0() -> u32 {
    1
}

/// Stores 8 fields, starting at `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C163F0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn copy_into_14_80c163f0(this: usize) -> u32 {
    let object_754 = read_u32(this + 0x754) as usize;
    if (object_754 as u32) == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C5_E2A8usize));
    write_f32(object_754 + 0x14, global);
    let object_754_2 = read_u32(this + 0x754) as usize;
    let global_2 = read_f32(platform::rel(0x80C5_E2ACusize));
    write_f32(object_754_2 + 0x18, global_2);
    let object_754_3 = read_u32(this + 0x754) as usize;
    let global_3 = read_f32(platform::rel(0x80C5_E2B0usize));
    write_f32(object_754_3 + 0x1C, global_3);
    let object_754_4 = read_u32(this + 0x754) as usize;
    let global_4 = read_f32(platform::rel(0x80C5_E2B4usize));
    write_f32(object_754_4 + 0x20, global_4);
    let object_754_5 = read_u32(this + 0x754) as usize;
    let global_5 = read_f32(platform::rel(0x80C5_E2B8usize));
    write_f32(object_754_5 + 0x24, global_5);
    let object_754_6 = read_u32(this + 0x754) as usize;
    let global_6 = read_f32(platform::rel(0x80C5_E2BCusize));
    write_f32(object_754_6 + 0x28, global_6);
    let object_754_7 = read_u32(this + 0x754) as usize;
    let global_7 = read_f32(platform::rel(0x80C5_E2C0usize));
    write_f32(object_754_7 + 0x2C, global_7);
    let object_754_8 = read_u32(this + 0x754) as usize;
    let global_8 = read_f32(platform::rel(0x80C5_E2C4usize));
    write_f32(object_754_8 + 0x30, global_8);
    object_754_8 as u32
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C16470` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80c4b0e0_80c16470(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80C4_B0E0usize), this as u32);
    if result != 0 {
        call1(platform::rel(0x806B_7690usize), result);
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    if field_348 == 0 {
        chosen = 0x117;
    } else {
        chosen = 0x115;
    }
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_3 = method_call(0x107, this as u32, chosen, stack as u32, 0, 0, field_b0, field_ac);
    let chosen_2: u32;
    if result_3 == 0 {
        chosen_2 = 0;
    } else {
        let field_0 = read_u32(result_3 as usize);
        chosen_2 = field_0;
    }
    chosen_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C16510` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c16510() -> f32 {
    let global = read_f32(platform::rel(0x80C5_E2D8usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C165C0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c165c0() -> u32 {
    let global = read_u16(platform::rel(0x80C5_E2D0usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C165D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c165d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_E2ECusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C165E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c165e0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C165F0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c165f0(this: usize) -> f32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method, object_5f8_2 as u32);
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
        let global = read_f32(platform::rel(0x80C5_E2C8usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_E2CCusize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C16690` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c16690(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C5_E2E4usize));
    let global_2 = read_f32(platform::rel(0x80C5_E2E0usize));
    let global_3 = read_f32(platform::rel(0x80C5_E2DCusize));
    write_f32(this, global_3);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global);
    global_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C166C0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c166c0() -> u32 {
    let global = read_u16(platform::rel(0x80C5_E2E8usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C166D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c166d0() -> u32 {
    let global = read_u16(platform::rel(0x80C5_E2F4usize)) as i16 as u32;
    global
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80C16760` (`d_en_bossNP`), 136 bytes.
pub unsafe fn call_slot_a0_80c16760(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_fb4 = u32::from(read_u8(this + 0xFB4));
    let chosen: u32;
    if field_fb4 != 0 {
        chosen = platform::rel(0x80C5_E270u32);
    } else {
        let object_af0 = read_u32(this + 0xAF0) as usize;
        let field_1c = read_u32(object_af0 + 0x1C);
        chosen = field_1c;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let field_b4 = read_f32(this + 0xB4);
        let global = read_f32(platform::rel(0x80C5_7854usize));
        let field_adc = read_f32(this + 0xADC);
        let field_ad8 = read_f32(this + 0xAD8);
        write_f32(stack, field_ad8);
        write_f32(stack + 4, field_adc);
        write_f32(stack + 8, fsubs(f64::from(field_b4), f64::from(global)));
        let object_af4 = read_u32(this + 0xAF4) as usize;
        let method = read_u32(object_af4 + 0xA0) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        let result = method_call((this + 0xAF4) as u32, chosen, 0, stack as u32, 0, 0, field_b4, field_ad8, field_adc);
        chosen_2 = result;
    } else {
        chosen_2 = this as u32;
    }
    chosen_2
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x80C167F0` (`d_en_bossNP`), 120 bytes.
pub unsafe fn call_8016c890_80c167f0(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_fb4 = u32::from(read_u8(this + 0xFB4));
    let chosen: u32;
    if field_fb4 != 0 {
        chosen = platform::rel(0x80C5_E258u32);
    } else {
        let object_af0 = read_u32(this + 0xAF0) as usize;
        let field_4 = read_u32(object_af0 + 4);
        chosen = field_4;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        let global = read_f32(platform::rel(0x80C5_7850usize));
        write_f32(stack, field_ac);
        write_f32(stack + 4, field_b0);
        write_f32(stack + 8, global);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result = method_call(chosen, 0, stack as u32, 0, 0, field_ac, field_b0);
        chosen_2 = result;
    } else {
        chosen_2 = this as u32;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C16870` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_800ae420_80c16870(arg3: u32) -> u32 {
    call1(0x800A_E420, arg3);
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x148));
    result_2
}

/// Calls `0x800AE500`.
///
/// # Original (untabled)
/// - Address: `0x80C16980` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ae500_80c16980(arg3: u32) -> u32 {
    let result = call1(0x800A_E500, arg3);
    result
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C16990` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c16990(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C16A70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c16a70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C16A80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c16a80() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80C16A90` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_1c_80c16a90(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C16AA0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c16aa0() {
}

/// Calls `0x80C4B9F0`.
///
/// # Original (untabled)
/// - Address: `0x80C16AB0` (`d_en_bossNP`), 96 bytes.
pub unsafe fn call_80c4b9f0_80c16ab0(this: usize) -> u32 {
    call1(platform::rel(0x80C4_B9F0usize), this as u32);
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80C5_7838usize));
    let field_ec = read_f32(this + 0xEC);
    let field_f0 = read_f32(this + 0xF0);
    write_f32(this + 0xFB8, global);
    write_u32(this + 0xFBC, 1);
    write_u32(this + 0xFC0, 0xFFFF_FFFF);
    write_f32(this + 0xFA4, field_e8);
    write_f32(this + 0xFA8, field_ec);
    write_f32(this + 0xFAC, field_f0);
    1
}

/// Calls `0x80C4BB50`.
///
/// # Original (untabled)
/// - Address: `0x80C16C90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c4bb50_80c16c90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_BB50usize), arg3);
    result
}

/// Calls `0x80C4BBF0`.
///
/// # Original (untabled)
/// - Address: `0x80C16CA0` (`d_en_bossNP`), 96 bytes.
pub unsafe fn call_80c4bbf0_80c16ca0(this: usize) -> u32 {
    call1(platform::rel(0x80C4_BBF0usize), this as u32);
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80C5_7838usize));
    let field_ec = read_f32(this + 0xEC);
    let field_f0 = read_f32(this + 0xF0);
    write_f32(this + 0xFB8, global);
    write_u32(this + 0xFBC, 1);
    write_u32(this + 0xFC0, 0xFFFF_FFFF);
    write_f32(this + 0xFA4, field_e8);
    write_f32(this + 0xFA8, field_ec);
    write_f32(this + 0xFAC, field_f0);
    1
}

/// Calls `0x80C4BC80`.
///
/// # Original (untabled)
/// - Address: `0x80C16E80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c4bc80_80c16e80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_BC80usize), arg3);
    result
}

/// Calls `0x80C4C160`.
///
/// # Original (untabled)
/// - Address: `0x80C16E90` (`d_en_bossNP`), 68 bytes.
pub unsafe fn call_80c4c160_80c16e90(this: usize) -> u32 {
    let result = call1(platform::rel(0x80C4_C160usize), this as u32);
    let field_e8 = read_f32(this + 0xE8);
    let field_ec = read_f32(this + 0xEC);
    let field_f0 = read_f32(this + 0xF0);
    write_f32(this + 0xFA4, field_e8);
    write_f32(this + 0xFA8, field_ec);
    write_f32(this + 0xFAC, field_f0);
    result
}

/// Calls `0x80C4C3F0`.
///
/// # Original (untabled)
/// - Address: `0x80C17210` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c4c3f0_80c17210(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C4_C3F0usize), arg3);
    result
}

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80C17220` (`d_en_bossNP`), 180 bytes.
pub unsafe fn call_80096240_80c17220(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u32(stack, 0x4330_0000);
    let field_7fbd3e60 = u32::from(read_u8(((result & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    let global = read_f32(platform::rel(0x80C5_7868usize));
    let field_120 = read_u32(this + 0x120);
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7848usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7848usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u8(this + 0x348, result as u8);
    let global_3 = read_f32(platform::rel(0x80C5_7838usize));
    write_f32(this + 0x11C, global);
    let global_4 = read_f32(platform::rel(0x80C5_E2F8usize));
    write_f32(this + 0xFA4, global_3);
    write_f32(this + 0xF4, (f64::from(fsubs(local_8, global_2)) * f64::from(global_4)) as f32);
    write_f32(this + 0xFA8, global_3);
    write_u16(this + 0x104, 0);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    let global_5 = read_u32(platform::rel(0x80C5_E2FCusize));
    write_u16(this + 0x500, global_5 as u16);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C172E0` (`d_en_bossNP`), 600 bytes.
pub unsafe fn step_through_800955f0_80c172e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_fb4 = u32::from(read_u8(this + 0xFB4));
    let global = read_f32(platform::rel(0x80C5_E320usize));
    let chosen: u32;
    let chosen_2: f32;
    if field_fb4 != 0 {
        chosen = platform::rel(0x80C5_E2A8u32);
        chosen_2 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_7844usize));
        chosen = platform::rel(0x80C5_0000u32);
        chosen_2 = global_2;
    }
    let field_fa4 = read_f32(this + 0xFA4);
    let field_f4 = read_f32(this + 0xF4);
    if field_fa4 < field_f4 {
        let field_11c = read_f32(this + 0x11C);
        write_f32(this + 0xFA4, fadds(f64::from(field_fa4), f64::from((f64::from(field_11c) * f64::from(chosen_2)) as f32)));
    } else {
        let field_11c_2 = read_f32(this + 0x11C);
        write_f32(this + 0xFA4, fsubs(f64::from(field_fa4), f64::from((f64::from(field_11c_2) * f64::from(chosen_2)) as f32)));
    }
    let field_114 = read_f32(this + 0x114);
    let field_fac = read_f32(this + 0xFAC);
    let field_fa8 = read_f32(this + 0xFA8);
    let field_fa4_2 = read_f32(this + 0xFA4);
    write_f32(stack + 8, (f64::from(field_fac) * f64::from(chosen_2)) as f32);
    write_f32(this + 0xFA8, fadds(f64::from(field_fa8), f64::from((f64::from(field_114) * f64::from(chosen_2)) as f32)));
    write_f32(stack, (f64::from(field_fa4_2) * f64::from(chosen_2)) as f32);
    write_f32(stack + 4, (f64::from(fadds(f64::from(field_fa8), f64::from((f64::from(field_114) * f64::from(chosen_2)) as f32))) * f64::from(chosen_2)) as f32);
    write_f32(this + 0xE8, (f64::from(field_fa4_2) * f64::from(chosen_2)) as f32);
    write_f32(this + 0xEC, (f64::from(fadds(f64::from(field_fa8), f64::from((f64::from(field_114) * f64::from(chosen_2)) as f32))) * f64::from(chosen_2)) as f32);
    write_f32(this + 0xF0, (f64::from(field_fac) * f64::from(chosen_2)) as f32);
    let method_call = platform::guest_fn!(0x8009_55F0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, chosen, fadds(f64::from(field_fa8), f64::from((f64::from(field_114) * f64::from(chosen_2)) as f32)), (f64::from(field_fa4_2) * f64::from(chosen_2)) as f32, (f64::from(field_fac) * f64::from(chosen_2)) as f32, chosen_2);
    let result_2 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_2 != 0 {
        let global_3 = read_f32(platform::rel(0x80C5_7838usize));
        write_f32(this + 0xFA8, global_3);
    }
    let result_3 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_3 != 0 {
        call1(0x800A_AF80, this as u32);
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_fa4_3 = read_f32(this + 0xFA4);
        let field_7fbd3e60 = u32::from(read_u8((((field_348.leading_zeros() >> 5) & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
        write_u32(stack + 0x10, 0x4330_0000);
        let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7848usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7848usize) + 4)));
        write_u32(stack + 0x14, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
        write_u8(this + 0x348, ((field_348.leading_zeros() >> 5) & 0xFF) as u8);
        write_f32(this + 0xFA4, -field_fa4_3);
        let global_5 = read_f32(platform::rel(0x80C5_E2F8usize));
        write_f32(this + 0xF4, (f64::from(fsubs(local_18, global_4)) * f64::from(global_5)) as f32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544 + 0x30) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x544) as u32, 0x511, field_5f0, 0, platform::rel(0x80C5_E2A8u32), fsubs(local_18, global_4), -field_fa4_3);
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0) as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60 + 0x570) as usize;
    call2(method_7, this as u32, field_102);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_2 + 0x544) as usize;
    call1(method_5, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_3 + 0x548) as usize;
    let result_8 = call1(method, this as u32);
    let field_500 = u32::from(read_u16(this + 0x500));
    let chosen_3: u32;
    if field_500 == 0 {
        let global_6 = u32::from(read_u8(platform::rel(0x80C5_E310usize)));
        let chosen_4: u32;
        if global_6 != 0 {
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_4 + 0x520) as usize;
            let result_9 = call1(method_3, this as u32);
            let object_348 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e60_2 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
            write_u16(this + 0x102, ((field_7fbd3e60_2 as i8 as u32).wrapping_mul(result_9)) as u16);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0xD4) as usize;
            let result_10 = call3(method_6, this as u32, platform::rel(0x80C7_0D0Cu32), 0x8042_C1A0);
            chosen_4 = result_10;
        } else {
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_6 + 0xD4) as usize;
            let result_11 = call2(method_2, this as u32, platform::rel(0x80C7_10CCu32));
            chosen_4 = result_11;
        }
        chosen_3 = chosen_4;
    } else {
        chosen_3 = result_8;
    }
    chosen_3
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C17540` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c17540(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C17820` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c17820() {
}

/// Calls the virtual method in slot `+0x34`.
///
/// # Original (untabled)
/// - Address: `0x80C17830` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_34_80c17830(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x34) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x54C, field_5f0, 0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C17850` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_8008c330_80c17850(this: usize) -> u32 {
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_2 = call2(method, this as u32, 0x8035_8284);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C178A0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c178a0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7878usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C178B0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c178b0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7844usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C178C0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c178c0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7870usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C178D0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c178d0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_787Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C178E0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c178e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7838usize));
    global
}

/// Calls the virtual method in slot `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x80C178F0` (`d_en_bossNP`), 52 bytes.
pub unsafe fn call_slot_4a4_80c178f0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x4A4) as usize;
    let result = call1(method, this as u32);
    ((result as i16 as u32) as i32 >> 1) as u32
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C17930` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c17930() -> u32 {
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C17940` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c17940() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7854usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C17950` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c17950() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7880usize));
    global
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80C17960` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_slot_30_80c17960(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
    let method = read_u32(object_544 + 0x30) as usize;
    let result = call4(method, (this + 0x544) as u32, 0x48A, field_5f0, 0);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80C17980` (`d_en_bossNP`), 40 bytes.
pub unsafe fn test_state_80c17980(this: usize) -> u32 {
    let field_fb4 = u32::from(read_u8(this + 0xFB4));
    if field_fb4 == 0 {
        let field_794 = read_u32(this + 0x794);
        if field_794 & 2 == 0 {
            return 0;
        }
    }
    1
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80C179B0` (`d_en_bossNP`), 40 bytes.
pub unsafe fn test_state_80c179b0(this: usize) -> u32 {
    let field_fb4 = u32::from(read_u8(this + 0xFB4));
    if field_fb4 == 0 {
        let field_794 = read_u32(this + 0x794);
        if field_794 & 2 == 0 {
            return 0;
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C179E0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn step_through_802d7b20_80c179e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0xE7C) != 0 {
                if arg3.wrapping_add(0xE7C) != 0 {
                    call2(0x802D_7B20, arg3.wrapping_add(0xE7C), 0);
                }
            }
            call2(0x800A_8B10, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 24 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C17A60` (`d_en_bossNP`), 1804 bytes.
pub unsafe fn step_through_80c182a0_80c17a60() -> u32 {
    // The original's frame of 0x160 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 86]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C5_EAF0usize));
    let global_2 = read_u32(platform::rel(0x80C5_EAF4usize));
    let global_3 = read_u32(platform::rel(0x80C5_EAF8usize));
    let global_4 = read_u32(platform::rel(0x80C5_EAFCusize));
    let global_5 = read_u32(platform::rel(0x80C5_EB00usize));
    let global_6 = read_u32(platform::rel(0x80C5_EB04usize));
    let global_7 = read_u32(platform::rel(0x80C5_EB08usize));
    let global_8 = read_u32(platform::rel(0x80C5_EB0Cusize));
    let global_9 = read_u32(platform::rel(0x80C5_EB10usize));
    write_u32(stack + 0x114, global);
    write_u32(stack + 0x118, global_2);
    write_u32(stack + 0x11C, global_3);
    write_u32(stack + 0x120, global_4);
    write_u32(stack + 0x124, global_5);
    write_u32(stack + 0x128, global_6);
    write_u32(stack + 0x12C, global_7);
    write_u32(stack + 0x130, global_8);
    write_u32(stack + 0x134, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_82A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80C5_EB08u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80C6_DE74u32), platform::rel(0x80C5_EC10u32));
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    write_u32(platform::rel(0x80C6_DE80usize), local_134);
    write_u32(platform::rel(0x80C6_DE84usize), local_138);
    write_u32(platform::rel(0x80C6_DE88usize), local_13c);
    write_u32(platform::rel(0x80C6_DE8Cusize), local_128);
    write_u32(platform::rel(0x80C6_DE90usize), local_12c);
    write_u32(platform::rel(0x80C6_DE94usize), local_130);
    write_u32(platform::rel(0x80C6_DE98usize), local_11c);
    write_u32(platform::rel(0x80C6_DE9Cusize), local_120);
    write_u32(platform::rel(0x80C6_DEA0usize), local_124);
    write_u32(platform::rel(0x80C6_DE74usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DEA4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DE74u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DE68u32), local_120, local_11c, local_130, local_12c, local_128);
    let global_10 = read_u32(platform::rel(0x80C5_EB14usize));
    let global_11 = read_u32(platform::rel(0x80C5_EB18usize));
    let global_12 = read_u32(platform::rel(0x80C5_EB1Cusize));
    let global_13 = read_u32(platform::rel(0x80C5_EB20usize));
    let global_14 = read_u32(platform::rel(0x80C5_EB24usize));
    let global_15 = read_u32(platform::rel(0x80C5_EB28usize));
    let global_16 = read_u32(platform::rel(0x80C5_EB2Cusize));
    let global_17 = read_u32(platform::rel(0x80C5_EB30usize));
    let global_18 = read_u32(platform::rel(0x80C5_EB34usize));
    write_u32(stack + 0xF0, global_10);
    write_u32(stack + 0xF4, global_11);
    write_u32(stack + 0xF8, global_12);
    write_u32(stack + 0xFC, global_13);
    write_u32(stack + 0x100, global_14);
    write_u32(stack + 0x104, global_15);
    write_u32(stack + 0x108, global_16);
    write_u32(stack + 0x10C, global_17);
    write_u32(stack + 0x110, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8290usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80C5_EB2Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_DEB4u32), platform::rel(0x80C5_EC38u32));
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    write_u32(platform::rel(0x80C6_DEC0usize), local_110);
    write_u32(platform::rel(0x80C6_DEC4usize), local_114);
    write_u32(platform::rel(0x80C6_DEC8usize), local_118);
    write_u32(platform::rel(0x80C6_DECCusize), local_104);
    write_u32(platform::rel(0x80C6_DED0usize), local_108);
    write_u32(platform::rel(0x80C6_DED4usize), local_10c);
    write_u32(platform::rel(0x80C6_DED8usize), local_f8);
    write_u32(platform::rel(0x80C6_DEDCusize), local_fc);
    write_u32(platform::rel(0x80C6_DEE0usize), local_100);
    write_u32(platform::rel(0x80C6_DEB4usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DEE4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DEB4u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DEA8u32), local_fc, local_f8, local_10c, local_108, local_104);
    let global_19 = read_u32(platform::rel(0x80C5_EB38usize));
    let global_20 = read_u32(platform::rel(0x80C5_EB3Cusize));
    let global_21 = read_u32(platform::rel(0x80C5_EB40usize));
    let global_22 = read_u32(platform::rel(0x80C5_EB44usize));
    let global_23 = read_u32(platform::rel(0x80C5_EB48usize));
    let global_24 = read_u32(platform::rel(0x80C5_EB4Cusize));
    let global_25 = read_u32(platform::rel(0x80C5_EB50usize));
    let global_26 = read_u32(platform::rel(0x80C5_EB54usize));
    let global_27 = read_u32(platform::rel(0x80C5_EB58usize));
    write_u32(stack + 0xCC, global_19);
    write_u32(stack + 0xD0, global_20);
    write_u32(stack + 0xD4, global_21);
    write_u32(stack + 0xD8, global_22);
    write_u32(stack + 0xDC, global_23);
    write_u32(stack + 0xE0, global_24);
    write_u32(stack + 0xE4, global_25);
    write_u32(stack + 0xE8, global_26);
    write_u32(stack + 0xEC, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8280usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80C5_EB50u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80C6_DEF4u32), platform::rel(0x80C5_EC64u32));
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    write_u32(platform::rel(0x80C6_DF00usize), local_ec);
    write_u32(platform::rel(0x80C6_DF04usize), local_f0);
    write_u32(platform::rel(0x80C6_DF08usize), local_f4);
    write_u32(platform::rel(0x80C6_DF0Cusize), local_e0);
    write_u32(platform::rel(0x80C6_DF10usize), local_e4);
    write_u32(platform::rel(0x80C6_DF14usize), local_e8);
    write_u32(platform::rel(0x80C6_DF18usize), local_d4);
    write_u32(platform::rel(0x80C6_DF1Cusize), local_d8);
    write_u32(platform::rel(0x80C6_DF20usize), local_dc);
    write_u32(platform::rel(0x80C6_DEF4usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DF24usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DEF4u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DEE8u32), local_d8, local_d4, local_e8, local_e4, local_e0);
    let global_28 = read_u32(platform::rel(0x80C5_EB5Cusize));
    let global_29 = read_u32(platform::rel(0x80C5_EB60usize));
    let global_30 = read_u32(platform::rel(0x80C5_EB64usize));
    let global_31 = read_u32(platform::rel(0x80C5_EB68usize));
    let global_32 = read_u32(platform::rel(0x80C5_EB6Cusize));
    let global_33 = read_u32(platform::rel(0x80C5_EB70usize));
    let global_34 = read_u32(platform::rel(0x80C5_EB74usize));
    let global_35 = read_u32(platform::rel(0x80C5_EB78usize));
    let global_36 = read_u32(platform::rel(0x80C5_EB7Cusize));
    write_u32(stack + 0xA8, global_28);
    write_u32(stack + 0xAC, global_29);
    write_u32(stack + 0xB0, global_30);
    write_u32(stack + 0xB4, global_31);
    write_u32(stack + 0xB8, global_32);
    write_u32(stack + 0xBC, global_33);
    write_u32(stack + 0xC0, global_34);
    write_u32(stack + 0xC4, global_35);
    write_u32(stack + 0xC8, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8270usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80C5_EB74u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_DF34u32), platform::rel(0x80C5_EC94u32));
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    write_u32(platform::rel(0x80C6_DF40usize), local_c8);
    write_u32(platform::rel(0x80C6_DF44usize), local_cc);
    write_u32(platform::rel(0x80C6_DF48usize), local_d0);
    write_u32(platform::rel(0x80C6_DF4Cusize), local_bc);
    write_u32(platform::rel(0x80C6_DF50usize), local_c0);
    write_u32(platform::rel(0x80C6_DF54usize), local_c4);
    write_u32(platform::rel(0x80C6_DF58usize), local_b0);
    write_u32(platform::rel(0x80C6_DF5Cusize), local_b4);
    write_u32(platform::rel(0x80C6_DF60usize), local_b8);
    write_u32(platform::rel(0x80C6_DF34usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DF64usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DF34u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DF28u32), local_b4, local_b0, local_c4, local_c0, local_bc);
    let global_37 = read_u32(platform::rel(0x80C5_EB80usize));
    let global_38 = read_u32(platform::rel(0x80C5_EB84usize));
    let global_39 = read_u32(platform::rel(0x80C5_EB88usize));
    let global_40 = read_u32(platform::rel(0x80C5_EB8Cusize));
    let global_41 = read_u32(platform::rel(0x80C5_EB90usize));
    let global_42 = read_u32(platform::rel(0x80C5_EB94usize));
    let global_43 = read_u32(platform::rel(0x80C5_EB98usize));
    let global_44 = read_u32(platform::rel(0x80C5_EB9Cusize));
    let global_45 = read_u32(platform::rel(0x80C5_EBA0usize));
    write_u32(stack + 0x84, global_37);
    write_u32(stack + 0x88, global_38);
    write_u32(stack + 0x8C, global_39);
    write_u32(stack + 0x90, global_40);
    write_u32(stack + 0x94, global_41);
    write_u32(stack + 0x98, global_42);
    write_u32(stack + 0x9C, global_43);
    write_u32(stack + 0xA0, global_44);
    write_u32(stack + 0xA4, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8260usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80C5_EB98u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80C6_DF74u32), platform::rel(0x80C5_ECC0u32));
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    write_u32(platform::rel(0x80C6_DF80usize), local_a4);
    write_u32(platform::rel(0x80C6_DF84usize), local_a8);
    write_u32(platform::rel(0x80C6_DF88usize), local_ac);
    write_u32(platform::rel(0x80C6_DF8Cusize), local_98);
    write_u32(platform::rel(0x80C6_DF90usize), local_9c);
    write_u32(platform::rel(0x80C6_DF94usize), local_a0);
    write_u32(platform::rel(0x80C6_DF98usize), local_8c);
    write_u32(platform::rel(0x80C6_DF9Cusize), local_90);
    write_u32(platform::rel(0x80C6_DFA0usize), local_94);
    write_u32(platform::rel(0x80C6_DF74usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DFA4usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DF74u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DF68u32), local_90, local_8c, local_a0, local_9c, local_98);
    let global_46 = read_u32(platform::rel(0x80C5_EBA4usize));
    let global_47 = read_u32(platform::rel(0x80C5_EBA8usize));
    let global_48 = read_u32(platform::rel(0x80C5_EBACusize));
    let global_49 = read_u32(platform::rel(0x80C5_EBB0usize));
    let global_50 = read_u32(platform::rel(0x80C5_EBB4usize));
    let global_51 = read_u32(platform::rel(0x80C5_EBB8usize));
    let global_52 = read_u32(platform::rel(0x80C5_EBBCusize));
    let global_53 = read_u32(platform::rel(0x80C5_EBC0usize));
    let global_54 = read_u32(platform::rel(0x80C5_EBC4usize));
    write_u32(stack + 0x60, global_46);
    write_u32(stack + 0x64, global_47);
    write_u32(stack + 0x68, global_48);
    write_u32(stack + 0x6C, global_49);
    write_u32(stack + 0x70, global_50);
    write_u32(stack + 0x74, global_51);
    write_u32(stack + 0x78, global_52);
    write_u32(stack + 0x7C, global_53);
    write_u32(stack + 0x80, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8250usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80C5_EBBCu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80C6_DFB4u32), platform::rel(0x80C5_ECE8u32));
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    write_u32(platform::rel(0x80C6_DFC0usize), local_80);
    write_u32(platform::rel(0x80C6_DFC4usize), local_84);
    write_u32(platform::rel(0x80C6_DFC8usize), local_88);
    write_u32(platform::rel(0x80C6_DFCCusize), local_74);
    write_u32(platform::rel(0x80C6_DFD0usize), local_78);
    write_u32(platform::rel(0x80C6_DFD4usize), local_7c);
    write_u32(platform::rel(0x80C6_DFD8usize), local_68);
    write_u32(platform::rel(0x80C6_DFDCusize), local_6c);
    write_u32(platform::rel(0x80C6_DFE0usize), local_70);
    write_u32(platform::rel(0x80C6_DFB4usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_DFE4usize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DFB4u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DFA8u32), local_6c, local_68, local_7c, local_78, local_74);
    let global_55 = read_u32(platform::rel(0x80C5_EBC8usize));
    let global_56 = read_u32(platform::rel(0x80C5_EBCCusize));
    let global_57 = read_u32(platform::rel(0x80C5_EBD0usize));
    let global_58 = read_u32(platform::rel(0x80C5_EBD4usize));
    let global_59 = read_u32(platform::rel(0x80C5_EBD8usize));
    let global_60 = read_u32(platform::rel(0x80C5_EBDCusize));
    let global_61 = read_u32(platform::rel(0x80C5_EBE0usize));
    let global_62 = read_u32(platform::rel(0x80C5_EBE4usize));
    let global_63 = read_u32(platform::rel(0x80C5_EBE8usize));
    write_u32(stack + 0x3C, global_55);
    write_u32(stack + 0x40, global_56);
    write_u32(stack + 0x44, global_57);
    write_u32(stack + 0x48, global_58);
    write_u32(stack + 0x4C, global_59);
    write_u32(stack + 0x50, global_60);
    write_u32(stack + 0x54, global_61);
    write_u32(stack + 0x58, global_62);
    write_u32(stack + 0x5C, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8240usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_19 = method_call(platform::rel(0x80C5_EBE0u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80C6_DFF4u32), platform::rel(0x80C5_ED0Cu32));
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    write_u32(platform::rel(0x80C6_E000usize), local_5c);
    write_u32(platform::rel(0x80C6_E004usize), local_60);
    write_u32(platform::rel(0x80C6_E008usize), local_64);
    write_u32(platform::rel(0x80C6_E00Cusize), local_50);
    write_u32(platform::rel(0x80C6_E010usize), local_54);
    write_u32(platform::rel(0x80C6_E014usize), local_58);
    write_u32(platform::rel(0x80C6_E018usize), local_44);
    write_u32(platform::rel(0x80C6_E01Cusize), local_48);
    write_u32(platform::rel(0x80C6_E020usize), local_4c);
    write_u32(platform::rel(0x80C6_DFF4usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_E024usize), result_19);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_DFF4u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_DFE8u32), local_48, local_44, local_58, local_54, local_50);
    let global_64 = read_u32(platform::rel(0x80C5_EBECusize));
    let global_65 = read_u32(platform::rel(0x80C5_EBF0usize));
    let global_66 = read_u32(platform::rel(0x80C5_EBF4usize));
    let global_67 = read_u32(platform::rel(0x80C5_EBF8usize));
    let global_68 = read_u32(platform::rel(0x80C5_EBFCusize));
    let global_69 = read_u32(platform::rel(0x80C5_EC00usize));
    let global_70 = read_u32(platform::rel(0x80C5_EC04usize));
    let global_71 = read_u32(platform::rel(0x80C5_EC08usize));
    let global_72 = read_u32(platform::rel(0x80C5_EC0Cusize));
    write_u32(stack + 0x18, global_64);
    write_u32(stack + 0x1C, global_65);
    write_u32(stack + 0x20, global_66);
    write_u32(stack + 0x24, global_67);
    write_u32(stack + 0x28, global_68);
    write_u32(stack + 0x2C, global_69);
    write_u32(stack + 0x30, global_70);
    write_u32(stack + 0x34, global_71);
    write_u32(stack + 0x38, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80C1_8230usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_22 = method_call(platform::rel(0x80C5_EC04u32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80C6_E034u32), platform::rel(0x80C5_ED34u32));
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    write_u32(platform::rel(0x80C6_E040usize), local_38);
    write_u32(platform::rel(0x80C6_E044usize), local_3c);
    write_u32(platform::rel(0x80C6_E048usize), local_40);
    write_u32(platform::rel(0x80C6_E04Cusize), local_2c);
    write_u32(platform::rel(0x80C6_E050usize), local_30);
    write_u32(platform::rel(0x80C6_E054usize), local_34);
    write_u32(platform::rel(0x80C6_E058usize), local_20);
    write_u32(platform::rel(0x80C6_E05Cusize), local_24);
    write_u32(platform::rel(0x80C6_E060usize), local_28);
    write_u32(platform::rel(0x80C6_E034usize), platform::rel(0x80C5_ED5Cu32));
    write_u32(platform::rel(0x80C6_E064usize), result_22);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_24 = method_call(platform::rel(0x80C6_E034u32), platform::rel(0x80C1_81D0u32), platform::rel(0x80C6_E028u32), local_24, local_20, local_34, local_30, local_2c);
    let global_73 = u32::from(read_u8(platform::rel(0x80C6_E068usize)));
    let chosen: u32;
    if (global_73 as i8 as u32) == 0 {
        let global_74 = read_f32(platform::rel(0x80C5_7838usize));
        let global_75 = read_f32(platform::rel(0x80C5_7884usize));
        let global_76 = read_f32(platform::rel(0x80C5_7888usize));
        let global_77 = read_f32(platform::rel(0x80C5_788Cusize));
        let global_78 = read_f32(platform::rel(0x80C5_7890usize));
        write_f32(stack + 0xC, global_75);
        write_f32(stack + 0x10, global_76);
        write_f32(stack + 0x14, global_77);
        write_f32(platform::rel(0x80C5_E314usize), global_75);
        write_f32(platform::rel(0x80C5_E318usize), global_76);
        write_f32(platform::rel(0x80C5_E31Cusize), global_77);
        write_f32(stack, global_78);
        write_f32(stack + 4, global_74);
        write_f32(stack + 8, global_74);
        write_f32(platform::rel(0x80C5_E33Cusize), global_78);
        write_f32(platform::rel(0x80C5_E340usize), global_74);
        write_f32(platform::rel(0x80C5_E344usize), global_74);
        write_u8(platform::rel(0x80C6_E068usize), 1);
        chosen = platform::rel(0x80C5_E2A8u32);
    } else {
        chosen = result_24;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C18170` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c18170(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}
