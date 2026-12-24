//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A003C0` (`d_enemiesNP`), 552 bytes.
pub unsafe fn step_through_80a00eb0_80a003c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_A850usize));
    let field_4 = read_u32(this + 4);
    let field_b0 = read_f32(this + 0xB0);
    write_u8(this + 0x933, (field_4 & 0xF) as u8);
    write_u32(this + 0x91C, (field_4 >> 4) & 0xF);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global)));
    write_u32(this + 0x920, 0);
    if field_4 & 0xF == 1 {
        write_u32(this + 0x920, (field_4 >> 8) & 0xF);
    } else {
        if field_4 & 0xF == 4 {
            write_u32(this + 0x920, (field_4 >> 8) & 0xFF);
        }
    }
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0EB0usize), fn(u32, u32, u32, u32, f32) -> u32);
    method_call(this as u32, (field_4 >> 4) & 0xF, field_4 & 0xF, field_4, field_b0);
    write_u32(this + 0x8D8, 0);
    write_u32(this + 0x8DC, 0);
    let global_2 = read_f32(platform::rel(0x80B2_A7DCusize));
    write_u8(this + 0x36D, 0);
    let global_3 = read_f32(platform::rel(0x80B2_A7D8usize));
    let global_4 = read_f32(platform::rel(0x80B3_2DCCusize));
    write_f32(this + 0xDC, global_4);
    let global_5 = read_f32(platform::rel(0x80B2_A7E4usize));
    write_f32(this + 0xE0, global_4);
    let global_6 = read_f32(platform::rel(0x80B2_A7E0usize));
    write_f32(this + 0xE4, global_4);
    let global_7 = read_u16(platform::rel(0x80B6_E788usize)) as i16 as u32;
    write_u16(this + 0x102, global_7 as u16);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_5);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_A808u32), platform::rel(0x80B2_A7D8u32), global_5, global_6, global_2, global_3);
    call3(0x8008_C3E0, (this + 0x824) as u32, this as u32, platform::rel(0x80B2_A82Cu32));
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x8C4, global_8 as u8);
    call1(platform::rel(0x80A0_0A90usize), this as u32);
    call1(platform::rel(0x80A0_0AB0usize), this as u32);
    call1(platform::rel(0x80A0_0AD0usize), this as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_A7E8u32), 0, platform::rel(0x80B2_A7F8u32));
    let field_91c = read_u32(this + 0x91C);
    if field_91c != 0 {
        let global_9 = read_f32(platform::rel(0x80B2_A854usize));
        write_f32(this + 0x8F8, global_9);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B6_E518u32));
        let global_10 = read_f32(platform::rel(0x80B2_A858usize));
        write_f32(this + 0x710, global_10);
    } else {
        let global_11 = read_f32(platform::rel(0x80B2_A85Cusize));
        write_f32(this + 0x8F8, global_11);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B6_E5D8u32));
        let global_12 = read_f32(platform::rel(0x80B2_A860usize));
        write_f32(this + 0x710, global_12);
    }
    call1(platform::rel(0x80A0_0940usize), this as u32);
    call1(platform::rel(0x80A0_1120usize), this as u32);
    let field_91c_2 = read_u32(this + 0x91C);
    if field_91c_2 != 0 {
        call1(platform::rel(0x80A0_12F0usize), this as u32);
    }
    let global_13 = read_f32(platform::rel(0x80B2_A864usize));
    let global_14 = read_f32(platform::rel(0x80B2_A868usize));
    let global_15 = read_f32(platform::rel(0x80B2_A854usize));
    write_f32(this + 0x70C, global_13);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0x714, global_14);
    write_f32(this + 0x718, global_15);
    write_u32(this + 0x71C, 0);
    write_u32(this + 0x720, platform::rel(0x80A0_0710u32));
    write_u32(this + 0x724, 0);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x628) as u32, this as u32, (this + 0x70C) as u32, 3, field_38f, (this + 0xDC) as u32, platform::rel(0x80A0_0710u32), global_14, global_13);
    call1(0x8007_F900, (this + 0x628) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A005F0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_8007fda0_80a005f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x628) as u32);
    let global = read_f32(platform::rel(0x80B3_2DCCusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let global_2 = read_u16(platform::rel(0x80B6_E788usize)) as i16 as u32;
    write_u16(this + 0x102, global_2 as u16);
    let object_5fc = read_u32(this + 0x5FC) as usize;
    let method_2 = read_u32(object_5fc + 0x14) as usize;
    call1(method_2, (this + 0x5FC) as u32);
    call1(platform::rel(0x80A0_1700usize), this as u32);
    call1(platform::rel(0x80A0_0940usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    write_u32(this + 0x90C, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A007C0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_virtual_80a007c0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let chosen_2: u32;
        if (object_4 as u32) != 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0x6C) as usize;
            let result = call1(method_2, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            let field_93c = u32::from(read_u8(((field_4.wrapping_add(field_0 as i8 as u32)).wrapping_add(0x93C)) as usize));
            let chosen_3: u32;
            if field_93c == 0 {
                let object_60_2 = read_u32(object_4 + 0x60) as usize;
                let method = read_u32(object_60_2 + 0x3F8) as usize;
                let result_2 = call3(method, object_4 as u32, field_4, 0xD);
                if result_2 != 0 {
                    write_u8(((field_4.wrapping_add(field_0 as i8 as u32)).wrapping_add(0x93C)) as usize, 1);
                }
                chosen_3 = result_2;
            } else {
                chosen_3 = result;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Returns the address of the member at `+0x38D`.
///
/// # Original (untabled)
/// - Address: `0x80A00870` (`d_enemiesNP`), 8 bytes.
pub unsafe fn member_at_38d_80a00870(arg3: u32) -> u32 {
    arg3.wrapping_add(0x38D)
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A00880` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_virtual_80a00880(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let chosen_2: u32;
        if (object_4 as u32) != 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0x6C) as usize;
            let result = call1(method_2, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            let field_936 = u32::from(read_u8(((field_4.wrapping_add(field_0 as i8 as u32)).wrapping_add(0x936)) as usize));
            let chosen_3: u32;
            if field_936 == 0 {
                write_u8(((field_4.wrapping_add(field_0 as i8 as u32)).wrapping_add(0x936)) as usize, 1);
                let object_60_2 = read_u32(object_4 + 0x60) as usize;
                let global = read_f32(platform::rel(0x80B3_2DD8usize));
                let method = read_u32(object_60_2 + 0x3FC) as usize;
                let global_2 = read_f32(platform::rel(0x80B2_A854usize));
                let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
                let result_2 = method_call(object_4 as u32, 1, 0, 0, global, global_2);
                chosen_3 = result_2;
            } else {
                chosen_3 = field_4.wrapping_add(field_0 as i8 as u32);
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A00930` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a00930() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01a40() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A01A50` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a01a50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_E558u32));
    result
}

/// Writes fixed values, starting at `+0x908`.
///
/// # Original (untabled)
/// - Address: `0x80A01A70` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_908_80a01a70(this: usize) {
    write_u32(this + 0x908, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01A80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01a80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01D30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01d30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01d40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01DD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01dd0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A01DE0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_d4_80a01de0(this: usize) -> u32 {
    let field_900 = read_u32(this + 0x900);
    if field_900 != 0 {
        write_u32(this + 0x900, field_900.wrapping_sub(1));
    }
    let field_900_2 = read_u32(this + 0x900);
    if field_900_2 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_E618u32));
    result
}

/// Calls `0x80A01600`.
///
/// # Original (untabled)
/// - Address: `0x80A01E20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80a01600_80a01e20(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x80A0_1600usize), arg3, 2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01E30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01e30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A01F30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a01f30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02140` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A022C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a022c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A025F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a025f0() {
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A02740` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a02740(this: usize) {
    let global = read_f32(platform::rel(0x80B2_A8A8usize));
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02750() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A027F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a027f0() {
}

/// Returns 8.
///
/// # Original (untabled)
/// - Address: `0x80A02800` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_8_80a02800() -> u32 {
    8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02810` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02820` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02820() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A02830` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a02830() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A02840` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a02840() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A02850` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a02850() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02860` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A02870` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a02870() {
}

/// Calls `0x8009EA50`.
///
/// # Original (untabled)
/// - Address: `0x80A02880` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8009ea50_80a02880(arg3: u32) -> u32 {
    let result = call1(0x8009_EA50, arg3.wrapping_add(0x464));
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A02890` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a02890() -> u32 {
    0
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A028A0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_8008c260_80a028a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x824), 0xFFFF_FFFF);
        call2(0x8006_CFA0, arg3.wrapping_add(0x728), 0xFFFF_FFFF);
        call2(0x8007_F810, arg3.wrapping_add(0x628), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x5FC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x5C4) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5C4), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A02960` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a02960() -> u32 {
    0
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A02970` (`d_enemiesNP`), 2012 bytes.
pub unsafe fn step_through_8015f7c0_80a02970() -> u32 {
    // The original's frame of 0x1a0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 102]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_30F8usize));
    let global_2 = read_u32(platform::rel(0x80B3_30FCusize));
    let global_3 = read_u32(platform::rel(0x80B3_3100usize));
    let global_4 = read_u32(platform::rel(0x80B3_3104usize));
    let global_5 = read_u32(platform::rel(0x80B3_3108usize));
    let global_6 = read_u32(platform::rel(0x80B3_310Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_3110usize));
    let global_8 = read_u32(platform::rel(0x80B3_3114usize));
    let global_9 = read_u32(platform::rel(0x80B3_3118usize));
    write_u32(stack + 0x154, global);
    write_u32(stack + 0x158, global_2);
    write_u32(stack + 0x15C, global_3);
    write_u32(stack + 0x160, global_4);
    write_u32(stack + 0x164, global_5);
    write_u32(stack + 0x168, global_6);
    write_u32(stack + 0x16C, global_7);
    write_u32(stack + 0x170, global_8);
    write_u32(stack + 0x174, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E518u32), platform::rel(0x80B3_3260u32), platform::rel(0x80B3_3110u32), global_8, global_7, global_6, global_5, global_4);
    let local_174 = read_u32(stack + 0x16C);
    let local_178 = read_u32(stack + 0x170);
    let local_17c = read_u32(stack + 0x174);
    let local_168 = read_u32(stack + 0x160);
    let local_16c = read_u32(stack + 0x164);
    let local_170 = read_u32(stack + 0x168);
    let local_15c = read_u32(stack + 0x154);
    let local_160 = read_u32(stack + 0x158);
    let local_164 = read_u32(stack + 0x15C);
    write_u32(platform::rel(0x80B6_E518usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E524usize), local_174);
    write_u32(platform::rel(0x80B6_E528usize), local_178);
    write_u32(platform::rel(0x80B6_E52Cusize), local_17c);
    write_u32(platform::rel(0x80B6_E530usize), local_168);
    write_u32(platform::rel(0x80B6_E534usize), local_16c);
    write_u32(platform::rel(0x80B6_E538usize), local_170);
    write_u32(platform::rel(0x80B6_E53Cusize), local_15c);
    write_u32(platform::rel(0x80B6_E540usize), local_160);
    write_u32(platform::rel(0x80B6_E544usize), local_164);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E518u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E508u32), local_160, local_15c, local_170, local_16c, local_168);
    let global_10 = read_u32(platform::rel(0x80B3_311Cusize));
    let global_11 = read_u32(platform::rel(0x80B3_3120usize));
    let global_12 = read_u32(platform::rel(0x80B3_3124usize));
    let global_13 = read_u32(platform::rel(0x80B3_3128usize));
    let global_14 = read_u32(platform::rel(0x80B3_312Cusize));
    let global_15 = read_u32(platform::rel(0x80B3_3130usize));
    let global_16 = read_u32(platform::rel(0x80B3_3134usize));
    let global_17 = read_u32(platform::rel(0x80B3_3138usize));
    let global_18 = read_u32(platform::rel(0x80B3_313Cusize));
    write_u32(stack + 0x130, global_10);
    write_u32(stack + 0x134, global_11);
    write_u32(stack + 0x138, global_12);
    write_u32(stack + 0x13C, global_13);
    write_u32(stack + 0x140, global_14);
    write_u32(stack + 0x144, global_15);
    write_u32(stack + 0x148, global_16);
    write_u32(stack + 0x14C, global_17);
    write_u32(stack + 0x150, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E558u32), platform::rel(0x80B3_3280u32), platform::rel(0x80B3_3134u32), global_17, global_16, global_15, global_14, global_13);
    let local_150 = read_u32(stack + 0x148);
    let local_154 = read_u32(stack + 0x14C);
    let local_158 = read_u32(stack + 0x150);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_14c = read_u32(stack + 0x144);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_140 = read_u32(stack + 0x138);
    write_u32(platform::rel(0x80B6_E558usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E564usize), local_150);
    write_u32(platform::rel(0x80B6_E568usize), local_154);
    write_u32(platform::rel(0x80B6_E56Cusize), local_158);
    write_u32(platform::rel(0x80B6_E570usize), local_144);
    write_u32(platform::rel(0x80B6_E574usize), local_148);
    write_u32(platform::rel(0x80B6_E578usize), local_14c);
    write_u32(platform::rel(0x80B6_E57Cusize), local_138);
    write_u32(platform::rel(0x80B6_E580usize), local_13c);
    write_u32(platform::rel(0x80B6_E584usize), local_140);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E558u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E548u32), local_13c, local_138, local_14c, local_148, local_144);
    let global_19 = read_u32(platform::rel(0x80B3_3140usize));
    let global_20 = read_u32(platform::rel(0x80B3_3144usize));
    let global_21 = read_u32(platform::rel(0x80B3_3148usize));
    let global_22 = read_u32(platform::rel(0x80B3_314Cusize));
    let global_23 = read_u32(platform::rel(0x80B3_3150usize));
    let global_24 = read_u32(platform::rel(0x80B3_3154usize));
    let global_25 = read_u32(platform::rel(0x80B3_3158usize));
    let global_26 = read_u32(platform::rel(0x80B3_315Cusize));
    let global_27 = read_u32(platform::rel(0x80B3_3160usize));
    write_u32(stack + 0x10C, global_19);
    write_u32(stack + 0x110, global_20);
    write_u32(stack + 0x114, global_21);
    write_u32(stack + 0x118, global_22);
    write_u32(stack + 0x11C, global_23);
    write_u32(stack + 0x120, global_24);
    write_u32(stack + 0x124, global_25);
    write_u32(stack + 0x128, global_26);
    write_u32(stack + 0x12C, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E598u32), platform::rel(0x80B3_32A0u32), platform::rel(0x80B3_3158u32), global_26, global_25, global_24, global_23, global_22);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    let local_134 = read_u32(stack + 0x12C);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_128 = read_u32(stack + 0x120);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_11c = read_u32(stack + 0x114);
    write_u32(platform::rel(0x80B6_E598usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E5A4usize), local_12c);
    write_u32(platform::rel(0x80B6_E5A8usize), local_130);
    write_u32(platform::rel(0x80B6_E5ACusize), local_134);
    write_u32(platform::rel(0x80B6_E5B0usize), local_120);
    write_u32(platform::rel(0x80B6_E5B4usize), local_124);
    write_u32(platform::rel(0x80B6_E5B8usize), local_128);
    write_u32(platform::rel(0x80B6_E5BCusize), local_114);
    write_u32(platform::rel(0x80B6_E5C0usize), local_118);
    write_u32(platform::rel(0x80B6_E5C4usize), local_11c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E598u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E588u32), local_118, local_114, local_128, local_124, local_120);
    let global_28 = read_u32(platform::rel(0x80B3_3164usize));
    let global_29 = read_u32(platform::rel(0x80B3_3168usize));
    let global_30 = read_u32(platform::rel(0x80B3_316Cusize));
    let global_31 = read_u32(platform::rel(0x80B3_3170usize));
    let global_32 = read_u32(platform::rel(0x80B3_3174usize));
    let global_33 = read_u32(platform::rel(0x80B3_3178usize));
    let global_34 = read_u32(platform::rel(0x80B3_317Cusize));
    let global_35 = read_u32(platform::rel(0x80B3_3180usize));
    let global_36 = read_u32(platform::rel(0x80B3_3184usize));
    write_u32(stack + 0xE8, global_28);
    write_u32(stack + 0xEC, global_29);
    write_u32(stack + 0xF0, global_30);
    write_u32(stack + 0xF4, global_31);
    write_u32(stack + 0xF8, global_32);
    write_u32(stack + 0xFC, global_33);
    write_u32(stack + 0x100, global_34);
    write_u32(stack + 0x104, global_35);
    write_u32(stack + 0x108, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E5D8u32), platform::rel(0x80B3_32C4u32), platform::rel(0x80B3_317Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    let local_110 = read_u32(stack + 0x108);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_104 = read_u32(stack + 0xFC);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_f8 = read_u32(stack + 0xF0);
    write_u32(platform::rel(0x80B6_E5D8usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E5E4usize), local_108);
    write_u32(platform::rel(0x80B6_E5E8usize), local_10c);
    write_u32(platform::rel(0x80B6_E5ECusize), local_110);
    write_u32(platform::rel(0x80B6_E5F0usize), local_fc);
    write_u32(platform::rel(0x80B6_E5F4usize), local_100);
    write_u32(platform::rel(0x80B6_E5F8usize), local_104);
    write_u32(platform::rel(0x80B6_E5FCusize), local_f0);
    write_u32(platform::rel(0x80B6_E600usize), local_f4);
    write_u32(platform::rel(0x80B6_E604usize), local_f8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E5D8u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E5C8u32), local_f4, local_f0, local_104, local_100, local_fc);
    let global_37 = read_u32(platform::rel(0x80B3_3188usize));
    let global_38 = read_u32(platform::rel(0x80B3_318Cusize));
    let global_39 = read_u32(platform::rel(0x80B3_3190usize));
    let global_40 = read_u32(platform::rel(0x80B3_3194usize));
    let global_41 = read_u32(platform::rel(0x80B3_3198usize));
    let global_42 = read_u32(platform::rel(0x80B3_319Cusize));
    let global_43 = read_u32(platform::rel(0x80B3_31A0usize));
    let global_44 = read_u32(platform::rel(0x80B3_31A4usize));
    let global_45 = read_u32(platform::rel(0x80B3_31A8usize));
    write_u32(stack + 0xC4, global_37);
    write_u32(stack + 0xC8, global_38);
    write_u32(stack + 0xCC, global_39);
    write_u32(stack + 0xD0, global_40);
    write_u32(stack + 0xD4, global_41);
    write_u32(stack + 0xD8, global_42);
    write_u32(stack + 0xDC, global_43);
    write_u32(stack + 0xE0, global_44);
    write_u32(stack + 0xE4, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E618u32), platform::rel(0x80B3_32E4u32), platform::rel(0x80B3_31A0u32), global_44, global_43, global_42, global_41, global_40);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    let local_ec = read_u32(stack + 0xE4);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_e0 = read_u32(stack + 0xD8);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_d4 = read_u32(stack + 0xCC);
    write_u32(platform::rel(0x80B6_E618usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E624usize), local_e4);
    write_u32(platform::rel(0x80B6_E628usize), local_e8);
    write_u32(platform::rel(0x80B6_E62Cusize), local_ec);
    write_u32(platform::rel(0x80B6_E630usize), local_d8);
    write_u32(platform::rel(0x80B6_E634usize), local_dc);
    write_u32(platform::rel(0x80B6_E638usize), local_e0);
    write_u32(platform::rel(0x80B6_E63Cusize), local_cc);
    write_u32(platform::rel(0x80B6_E640usize), local_d0);
    write_u32(platform::rel(0x80B6_E644usize), local_d4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E618u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E608u32), local_d0, local_cc, local_e0, local_dc, local_d8);
    let global_46 = read_u32(platform::rel(0x80B3_31ACusize));
    let global_47 = read_u32(platform::rel(0x80B3_31B0usize));
    let global_48 = read_u32(platform::rel(0x80B3_31B4usize));
    let global_49 = read_u32(platform::rel(0x80B3_31B8usize));
    let global_50 = read_u32(platform::rel(0x80B3_31BCusize));
    let global_51 = read_u32(platform::rel(0x80B3_31C0usize));
    let global_52 = read_u32(platform::rel(0x80B3_31C4usize));
    let global_53 = read_u32(platform::rel(0x80B3_31C8usize));
    let global_54 = read_u32(platform::rel(0x80B3_31CCusize));
    write_u32(stack + 0xA0, global_46);
    write_u32(stack + 0xA4, global_47);
    write_u32(stack + 0xA8, global_48);
    write_u32(stack + 0xAC, global_49);
    write_u32(stack + 0xB0, global_50);
    write_u32(stack + 0xB4, global_51);
    write_u32(stack + 0xB8, global_52);
    write_u32(stack + 0xBC, global_53);
    write_u32(stack + 0xC0, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E658u32), platform::rel(0x80B3_3308u32), platform::rel(0x80B3_31C4u32), global_53, global_52, global_51, global_50, global_49);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_c8 = read_u32(stack + 0xC0);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_bc = read_u32(stack + 0xB4);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_b0 = read_u32(stack + 0xA8);
    write_u32(platform::rel(0x80B6_E658usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E664usize), local_c0);
    write_u32(platform::rel(0x80B6_E668usize), local_c4);
    write_u32(platform::rel(0x80B6_E66Cusize), local_c8);
    write_u32(platform::rel(0x80B6_E670usize), local_b4);
    write_u32(platform::rel(0x80B6_E674usize), local_b8);
    write_u32(platform::rel(0x80B6_E678usize), local_bc);
    write_u32(platform::rel(0x80B6_E67Cusize), local_a8);
    write_u32(platform::rel(0x80B6_E680usize), local_ac);
    write_u32(platform::rel(0x80B6_E684usize), local_b0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E658u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E648u32), local_ac, local_a8, local_bc, local_b8, local_b4);
    let global_55 = read_u32(platform::rel(0x80B3_31D0usize));
    let global_56 = read_u32(platform::rel(0x80B3_31D4usize));
    let global_57 = read_u32(platform::rel(0x80B3_31D8usize));
    let global_58 = read_u32(platform::rel(0x80B3_31DCusize));
    let global_59 = read_u32(platform::rel(0x80B3_31E0usize));
    let global_60 = read_u32(platform::rel(0x80B3_31E4usize));
    let global_61 = read_u32(platform::rel(0x80B3_31E8usize));
    let global_62 = read_u32(platform::rel(0x80B3_31ECusize));
    let global_63 = read_u32(platform::rel(0x80B3_31F0usize));
    write_u32(stack + 0x7C, global_55);
    write_u32(stack + 0x80, global_56);
    write_u32(stack + 0x84, global_57);
    write_u32(stack + 0x88, global_58);
    write_u32(stack + 0x8C, global_59);
    write_u32(stack + 0x90, global_60);
    write_u32(stack + 0x94, global_61);
    write_u32(stack + 0x98, global_62);
    write_u32(stack + 0x9C, global_63);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E698u32), platform::rel(0x80B3_3324u32), platform::rel(0x80B3_31E8u32), global_62, global_61, global_60, global_59, global_58);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    write_u32(platform::rel(0x80B6_E698usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E6A4usize), local_9c);
    write_u32(platform::rel(0x80B6_E6A8usize), local_a0);
    write_u32(platform::rel(0x80B6_E6ACusize), local_a4);
    write_u32(platform::rel(0x80B6_E6B0usize), local_90);
    write_u32(platform::rel(0x80B6_E6B4usize), local_94);
    write_u32(platform::rel(0x80B6_E6B8usize), local_98);
    write_u32(platform::rel(0x80B6_E6BCusize), local_84);
    write_u32(platform::rel(0x80B6_E6C0usize), local_88);
    write_u32(platform::rel(0x80B6_E6C4usize), local_8c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E698u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E688u32), local_88, local_84, local_98, local_94, local_90);
    let global_64 = read_u32(platform::rel(0x80B3_31F4usize));
    let global_65 = read_u32(platform::rel(0x80B3_31F8usize));
    let global_66 = read_u32(platform::rel(0x80B3_31FCusize));
    let global_67 = read_u32(platform::rel(0x80B3_3200usize));
    let global_68 = read_u32(platform::rel(0x80B3_3204usize));
    let global_69 = read_u32(platform::rel(0x80B3_3208usize));
    let global_70 = read_u32(platform::rel(0x80B3_320Cusize));
    let global_71 = read_u32(platform::rel(0x80B3_3210usize));
    let global_72 = read_u32(platform::rel(0x80B3_3214usize));
    write_u32(stack + 0x58, global_64);
    write_u32(stack + 0x5C, global_65);
    write_u32(stack + 0x60, global_66);
    write_u32(stack + 0x64, global_67);
    write_u32(stack + 0x68, global_68);
    write_u32(stack + 0x6C, global_69);
    write_u32(stack + 0x70, global_70);
    write_u32(stack + 0x74, global_71);
    write_u32(stack + 0x78, global_72);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E6D8u32), platform::rel(0x80B3_3344u32), platform::rel(0x80B3_320Cu32), global_71, global_70, global_69, global_68, global_67);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    write_u32(platform::rel(0x80B6_E6D8usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E6E4usize), local_78);
    write_u32(platform::rel(0x80B6_E6E8usize), local_7c);
    write_u32(platform::rel(0x80B6_E6ECusize), local_80);
    write_u32(platform::rel(0x80B6_E6F0usize), local_6c);
    write_u32(platform::rel(0x80B6_E6F4usize), local_70);
    write_u32(platform::rel(0x80B6_E6F8usize), local_74);
    write_u32(platform::rel(0x80B6_E6FCusize), local_60);
    write_u32(platform::rel(0x80B6_E700usize), local_64);
    write_u32(platform::rel(0x80B6_E704usize), local_68);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E6D8u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E6C8u32), local_64, local_60, local_74, local_70, local_6c);
    let global_73 = read_u32(platform::rel(0x80B3_3218usize));
    let global_74 = read_u32(platform::rel(0x80B3_321Cusize));
    let global_75 = read_u32(platform::rel(0x80B3_3220usize));
    let global_76 = read_u32(platform::rel(0x80B3_3224usize));
    let global_77 = read_u32(platform::rel(0x80B3_3228usize));
    let global_78 = read_u32(platform::rel(0x80B3_322Cusize));
    let global_79 = read_u32(platform::rel(0x80B3_3230usize));
    let global_80 = read_u32(platform::rel(0x80B3_3234usize));
    let global_81 = read_u32(platform::rel(0x80B3_3238usize));
    write_u32(stack + 0x34, global_73);
    write_u32(stack + 0x38, global_74);
    write_u32(stack + 0x3C, global_75);
    write_u32(stack + 0x40, global_76);
    write_u32(stack + 0x44, global_77);
    write_u32(stack + 0x48, global_78);
    write_u32(stack + 0x4C, global_79);
    write_u32(stack + 0x50, global_80);
    write_u32(stack + 0x54, global_81);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E718u32), platform::rel(0x80B3_3360u32), platform::rel(0x80B3_3230u32), global_80, global_79, global_78, global_77, global_76);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    write_u32(platform::rel(0x80B6_E718usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E724usize), local_54);
    write_u32(platform::rel(0x80B6_E728usize), local_58);
    write_u32(platform::rel(0x80B6_E72Cusize), local_5c);
    write_u32(platform::rel(0x80B6_E730usize), local_48);
    write_u32(platform::rel(0x80B6_E734usize), local_4c);
    write_u32(platform::rel(0x80B6_E738usize), local_50);
    write_u32(platform::rel(0x80B6_E73Cusize), local_3c);
    write_u32(platform::rel(0x80B6_E740usize), local_40);
    write_u32(platform::rel(0x80B6_E744usize), local_44);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E718u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E708u32), local_40, local_3c, local_50, local_4c, local_48);
    let global_82 = read_u32(platform::rel(0x80B3_323Cusize));
    let global_83 = read_u32(platform::rel(0x80B3_3240usize));
    let global_84 = read_u32(platform::rel(0x80B3_3244usize));
    let global_85 = read_u32(platform::rel(0x80B3_3248usize));
    let global_86 = read_u32(platform::rel(0x80B3_324Cusize));
    let global_87 = read_u32(platform::rel(0x80B3_3250usize));
    let global_88 = read_u32(platform::rel(0x80B3_3254usize));
    let global_89 = read_u32(platform::rel(0x80B3_3258usize));
    let global_90 = read_u32(platform::rel(0x80B3_325Cusize));
    write_u32(stack + 0x10, global_82);
    write_u32(stack + 0x14, global_83);
    write_u32(stack + 0x18, global_84);
    write_u32(stack + 0x1C, global_85);
    write_u32(stack + 0x20, global_86);
    write_u32(stack + 0x24, global_87);
    write_u32(stack + 0x28, global_88);
    write_u32(stack + 0x2C, global_89);
    write_u32(stack + 0x30, global_90);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E758u32), platform::rel(0x80B3_3380u32), platform::rel(0x80B3_3254u32), global_89, global_88, global_87, global_86, global_85);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u32(platform::rel(0x80B6_E758usize), platform::rel(0x80B3_33A4u32));
    write_u32(platform::rel(0x80B6_E764usize), local_30);
    write_u32(platform::rel(0x80B6_E768usize), local_34);
    write_u32(platform::rel(0x80B6_E76Cusize), local_38);
    write_u32(platform::rel(0x80B6_E770usize), local_24);
    write_u32(platform::rel(0x80B6_E774usize), local_28);
    write_u32(platform::rel(0x80B6_E778usize), local_2c);
    write_u32(platform::rel(0x80B6_E77Cusize), global_82);
    write_u32(platform::rel(0x80B6_E780usize), local_1c);
    write_u32(platform::rel(0x80B6_E784usize), local_20);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E758u32), platform::rel(0x80A0_3150u32), platform::rel(0x80B6_E748u32), local_1c, global_82, local_2c, local_28, local_24);
    let global_91 = read_f32(platform::rel(0x80B2_A864usize));
    let global_92 = read_f32(platform::rel(0x80B2_A860usize));
    let global_93 = read_f32(platform::rel(0x80B2_A868usize));
    let global_94 = read_f32(platform::rel(0x80B2_A854usize));
    write_f32(platform::rel(0x80B6_E78Cusize), global_91);
    write_f32(platform::rel(0x80B6_E790usize), global_92);
    write_f32(platform::rel(0x80B6_E794usize), global_93);
    write_f32(platform::rel(0x80B6_E798usize), global_94);
    write_f32(stack + 8, global_91);
    write_f32(stack + 0xC, global_92);
    write_f32(stack, global_93);
    write_f32(stack + 4, global_94);
    platform::rel(0x80B6_E78Cu32)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A031B0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a031b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A03240` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a03240(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 7 fields, starting at `+0x900C0`.
///
/// # Original (untabled)
/// - Address: `0x80A03320` (`d_enemiesNP`), 140 bytes.
pub unsafe fn copy_into_900c0_80a03320(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let pointer = read_u32(0x8042_9DD0) as usize;
    let pointer_2 = read_u32(0x8042_9F7C) as usize;
    write_u8(pointer + 0x0009_00C0, (field_4 & 0xF) as u8);
    let pointer_3 = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer_3 + 0x0009_00C1, ((field_4 >> 4) & 0xF) as u8);
    let pointer_4 = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer_4 + 0x0009_00C2, ((field_4 >> 8) & 0xFF) as u8);
    let pointer_5 = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer_5 + 0x0009_00C3, ((field_4 >> 16) & 0xF) as u8);
    let pointer_6 = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer_6 + 0x0009_00C4, ((field_4 >> 20) & 0xF) as u8);
    let field_af4 = read_u32(pointer_2 + 0xAF4);
    if (field_af4 as i32) >= 0 {
        let pointer_7 = read_u32(0x8042_9DD0) as usize;
        write_u32(pointer_7 + 0x0009_00EC, field_4 >> 24);
    }
    write_u8(this + 0x524, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A034C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a034c0() -> u32 {
    1
}

/// Reads the field at `+0x274`.
///
/// # Original (untabled)
/// - Address: `0x80A034D0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_274_80a034d0(this: usize) -> u32 {
    let field_274 = read_u32(this + 0x274);
    field_274 & 0x001F_E000
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A034E0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80a034e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A03540` (`d_enemiesNP`), 140 bytes.
pub unsafe fn create_80a03540() -> u32 {
    let result = call1(0x8016_28C0, 0x6E8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_36C0u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_36C0u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        call2(0x8008_C200, result.wrapping_add(0x5BC), platform::rel(0x80B3_30E0u32));
    }
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A035D0` (`d_enemiesNP`), 508 bytes.
pub unsafe fn step_through_8006cf10_80a035d0(this: usize) -> u32 {
    let result = call2(0x8006_CF10, this as u32, 0xE3);
    let chosen: u32;
    if (result as i32) >= (2u32 as i32) {
        chosen = 2;
    } else {
        call1(platform::rel(0x80A0_3B10usize), this as u32);
        let global = read_f32(platform::rel(0x80B2_A990usize));
        let global_2 = read_f32(platform::rel(0x80B2_A994usize));
        let global_3 = read_f32(platform::rel(0x80B2_A998usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        write_u8(this + 0x36D, 0);
        write_u8(this + 0x6DD, 0);
        write_u16(this + 0x6B2, 0);
        write_f32(this + 0x660, global_2);
        write_f32(this + 0x664, global_2);
        write_f32(this + 0x668, global_3);
        write_f32(this + 0x66C, global_3);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_A95Cu32), global_2, global);
        let field_660 = read_f32(this + 0x660);
        let field_664 = read_f32(this + 0x664);
        let field_668 = read_f32(this + 0x668);
        let field_66c = read_f32(this + 0x66C);
        write_f32(this + 0x164, field_660);
        write_f32(this + 0x168, field_664);
        write_f32(this + 0x16C, field_668);
        write_f32(this + 0x170, field_66c);
        write_u8(this + 0x1E6, 1);
        let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, field_668, field_664, field_660);
        call3(0x8008_C3E0, (this + 0x5BC) as u32, this as u32, platform::rel(0x80B2_A938u32));
        let global_4 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x65C, global_4 as u8);
        call1(0x8008_C330, (this + 0x5BC) as u32);
        call1(platform::rel(0x80A0_3E70usize), this as u32);
        write_u16(this + 0x6BC, 0);
        write_u8(this + 0x6D4, 0);
        write_u8(this + 0x6CC, 0xFF);
        write_u16(this + 0x6B4, 0);
        write_u8(this + 0x6C4, 0xFF);
        write_u16(this + 0x6BE, 0);
        write_u8(this + 0x6D5, 0);
        write_u8(this + 0x6CD, 0xFF);
        write_u16(this + 0x6B6, 0);
        write_u8(this + 0x6C5, 0xFF);
        write_u16(this + 0x6C0, 0);
        write_u8(this + 0x6D6, 0);
        write_u8(this + 0x6CE, 0xFF);
        write_u16(this + 0x6B8, 0);
        write_u8(this + 0x6C6, 0xFF);
        write_u16(this + 0x6C2, 0);
        write_u8(this + 0x6D7, 0);
        write_u8(this + 0x6CF, 0xFF);
        write_u16(this + 0x6BA, 0);
        write_u8(this + 0x6C7, 0xFF);
        let result_8 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        let global_5 = read_f32(platform::rel(0x80B2_A994usize));
        let global_6 = read_f32(platform::rel(0x80B2_A99Cusize));
        let field_7f4d56d0 = read_f32(((result_8.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x80B2_A930u32))) as usize);
        let field_7f4d56dc = read_u16(((result_8.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_A924u32))) as usize) as i16 as u32;
        let global_7 = read_f32(platform::rel(0x80B2_A984usize));
        let global_8 = read_f32(platform::rel(0x80B2_A980usize));
        let global_9 = read_f32(platform::rel(0x80B2_A98Cusize));
        let global_10 = read_f32(platform::rel(0x80B2_A988usize));
        let field_ac = read_f32(this + 0xAC);
        write_u8(this + 0x348, result_8 as u8);
        write_u8(this + 0x6E1, result_8 as u8);
        write_u16(this + 0x500, 0);
        write_f32(this + 0xE8, field_7f4d56d0);
        write_f32(this + 0xEC, global_5);
        write_f32(this + 0xF0, global_5);
        write_u16(this + 0x102, field_7f4d56dc as u16);
        write_f32(this + 0xD0, global_5);
        write_f32(this + 0xD4, global_6);
        write_f32(this + 0xD8, global_5);
        write_f32(this + 0x320, global_8);
        write_f32(this + 0x324, global_7);
        write_f32(this + 0x318, global_10);
        write_f32(this + 0x31C, global_9);
        write_f32(this + 0x6A8, global_6);
        write_f32(this + 0x6A0, field_ac);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_E7B8u32), platform::rel(0x80B2_A980u32), platform::rel(0x80B2_A930u32), result_8.rotate_left(2) & 0x3FC, global_6, global_5, field_7f4d56d0, global_9, global_10, global_7, global_8);
        chosen = 1;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A037D0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_80a03c90_80a037d0(this: usize) -> u32 {
    let field_6b2 = u32::from(read_u16(this + 0x6B2));
    if field_6b2 != 0 {
        write_u16(this + 0x6B2, field_6b2.wrapping_sub(1) as u16);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_6b2);
    call1(platform::rel(0x80A0_3C90usize), this as u32);
    call1(platform::rel(0x80A0_42C0usize), this as u32);
    call1(platform::rel(0x80A0_4750usize), this as u32);
    call1(platform::rel(0x80A0_38B0usize), this as u32);
    call1(platform::rel(0x80A0_3E70usize), this as u32);
    call1(0x8008_C2C0, (this + 0x5BC) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A03A60` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_virtual_80a03a60(this: usize, arg4: usize, arg5: usize) -> u32 {
    let field_6dd = u32::from(read_u8(this + 0x6DD));
    let field_4 = read_u32(arg4 + 4);
    let object_4 = read_u32(arg5 + 4) as usize;
    if field_6dd == 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method_3, object_4 as u32);
        if result == 0 {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x3F4) as usize;
            call3(method_2, object_4 as u32, this as u32, 0);
        }
    }
    let object_60_3 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60_3 + 0x6C) as usize;
    let result_3 = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result_3 as usize));
    write_u8(((field_4.wrapping_add(field_0 as i8 as u32)).wrapping_add(0x6C8)) as usize, field_0 as u8);
    field_4.wrapping_add(field_0 as i8 as u32)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A03D70` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_virtual_80a03d70(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x6C) as usize;
        let result = call3(method_3, object_4 as u32, arg4 as u32, object_4 as u32);
        let field_0 = u32::from(read_u8(result as usize));
        write_u8((((object_4_2 as u32).wrapping_add(field_0 as i8 as u32)).wrapping_add(0x6D0)) as usize, 1);
        chosen = (object_4_2 as u32).wrapping_add(field_0 as i8 as u32);
    } else {
        chosen = this as u32;
    }
    let field_2d = u32::from(read_u8(arg4 + 0x2D));
    let chosen_2: u32;
    if field_2d == 1 {
        let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x130) as usize;
        let result_2 = call3(method, object_4_2 as u32, this as u32, arg4 as u32);
        chosen_2 = result_2;
    } else {
        chosen_2 = chosen;
    }
    let field_2d_2 = u32::from(read_u8(arg4 + 0x2D));
    let chosen_3: u32;
    if field_2d_2 == 2 {
        let object_60_3 = read_u32(object_4_2 + 0x60) as usize;
        let method_2 = read_u32(object_60_3 + 0x134) as usize;
        let result_3 = call3(method_2, object_4_2 as u32, this as u32, arg4 as u32);
        chosen_3 = result_3;
    } else {
        chosen_3 = chosen_2;
    }
    chosen_3
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A03E40` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a03e40(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80A046A0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn call_800b56e0_80a046a0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_A9F4usize));
    let global_2 = read_f32(platform::rel(0x80B2_A9F8usize));
    write_f32(stack + 0x10, global);
    let global_3 = read_f32(platform::rel(0x80B2_A9FCusize));
    write_f32(stack + 0x14, global);
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global_2);
    write_u32(this + 0x694, 0);
    let field_320 = read_f32(this + 0x320);
    write_f32(stack, field_320);
    let field_324 = read_f32(this + 0x324);
    write_f32(stack + 4, field_324);
    let field_318 = read_f32(this + 0x318);
    write_f32(stack + 8, (f64::from(global_3) * f64::from(field_318)) as f32);
    let field_31c = read_f32(this + 0x31C);
    write_f32(stack + 0xC, (f64::from(global_3) * f64::from(field_31c)) as f32);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, stack as u32, (stack + 0x10) as u32, field_349, global_3, global);
    if result != 0 {
        write_u32(this + 0x694, 1);
    }
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A04D00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a04d00() {
}

/// Calls `0x80A045A0`.
///
/// # Original (untabled)
/// - Address: `0x80A04E80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80a045a0_80a04e80(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x80A0_45A0usize), arg3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A04E90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a04e90() {
}

/// Stores to `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80A04FF0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_b4_80a04ff0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_A9BCusize));
    write_f32(this + 0xB4, global);
}

/// Calls `0x80A045A0`.
///
/// # Original (untabled)
/// - Address: `0x80A05270` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80a045a0_80a05270(this: usize) -> u32 {
    write_u16(this + 0x500, 0x5A);
    let result = call2(platform::rel(0x80A0_45A0usize), this as u32, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A05280` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a05280() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A05310` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800a16a0_80a05310(this: usize) -> u32 {
    call1(0x800A_16A0, this as u32);
    let global = read_f32(platform::rel(0x80B2_AA4Cusize));
    let field_e8 = read_f32(this + 0xE8);
    let global_2 = read_f32(platform::rel(0x80B2_A994usize));
    let global_3 = read_f32(0x8042_C1C0);
    let global_4 = read_f32(0x8042_C1B8);
    let global_5 = read_f32(0x8042_C1BC);
    write_f32(this + 0xE8, (f64::from(global) * f64::from(field_e8)) as f32);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_3);
    write_f32(this + 0xFC, global_2);
    write_f32(this + 0x114, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_45A0usize), fn(u32, u32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, 2, global_3, global_2, global_5, (f64::from(global) * f64::from(field_e8)) as f32);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A053A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a053a0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A053B0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_8006cde0_80a053b0(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    if field_348 == field_459 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x500) as u16);
    } else {
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_sub(0x500) as u16);
    }
    let field_459_2 = u32::from(read_u8(this + 0x459));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7f4d55b0 = read_u16(((field_459_2 << 1).wrapping_add(platform::rel(0x80B2_AA50u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7f4d55b0) as u16);
    call3(0x8006_CDE0, this as u32, platform::rel(0x80B2_AA50u32), field_102);
    call1(0x8009_55F0, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_4 = call2(0x8006_4F50, this as u32, 0);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A05460` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a05460() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A05470` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_8008c260_80a05470(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A059E0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a05ac0_80a059e0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A0_5AC0usize), field_30);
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
/// - Address: `0x80A05C30` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a05c30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A05E70` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8016d4b0_80a05e70(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x5BC) as u32) != 0 {
            write_u32(this + 0x5BC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5BC) as u32, 0x8032_9958);
            if ((this + 0x5BC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5BC) as u32, 0);
            }
        }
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A05F30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a05f30() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A063D0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80a06030_80a063d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0xC, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0xE, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_6030usize), fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x74C) as u32, stack as u32, field_b0, field_ac);
    let field_1161 = u32::from(read_u8(this + 0x1161));
    if field_1161 != 0 {
        call1(platform::rel(0x80A0_6080usize), (this + 0x74C) as u32);
    } else {
        call1(platform::rel(0x80A0_60E0usize), (this + 0x74C) as u32);
    }
    let field_115e = read_u16(this + 0x115E) as i16 as u32;
    write_u16(this + 0x115E, field_115e.wrapping_sub(0x100) as u16);
    let result_4 = call2(platform::rel(0x80A0_6560usize), this as u32, field_115e);
    let field_390 = u32::from(read_u8(this + 0x390));
    let chosen: u32;
    if field_390 == 0 {
        let result_5 = call1(platform::rel(0x80A0_6480usize), this as u32);
        chosen = result_5;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Writes fixed values, starting at `+0x1161`.
///
/// # Original (untabled)
/// - Address: `0x80A06AE0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn reset_1161_80a06ae0(this: usize) {
    let field_1161 = u32::from(read_u8(this + 0x1161));
    if field_1161 != 0 {
        return;
    }
    write_u8(this + 0x1161, 1);
    write_u8(this + 0x1152, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A06B80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a06b80() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A06B90` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80a61b20_80a06b90(this: usize) -> u32 {
    call1(platform::rel(0x80A6_1B20usize), this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_3 = call1(0x8016_9020, (this + 0x584) as u32);
    let chosen: u32;
    if result_3 != 0 {
        call1(platform::rel(0x80A0_6760usize), this as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_5 = call2(method_2, this as u32, platform::rel(0x80B7_1F10u32));
        chosen = result_5;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A06C10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a06c10() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A06C20` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a06c20(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x213, stack as u32, 0);
    result_2
}

/// Writes fixed values, starting at `+0x1161`.
///
/// # Original (untabled)
/// - Address: `0x80A06C70` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_1161_80a06c70(this: usize) {
    write_u8(this + 0x1161, 0);
}

/// Reads the field at `+0x115C`.
///
/// # Original (untabled)
/// - Address: `0x80A06C80` (`d_enemiesNP`), 52 bytes.
pub unsafe fn get_115c_80a06c80(this: usize) -> u32 {
    let field_115c = read_u16(this + 0x115C) as i16 as u32;
    field_115c.leading_zeros() >> 5
}

/// Calls `0x80A06930`.
///
/// # Original (untabled)
/// - Address: `0x80A06C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a06930_80a06c90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_6930usize), arg3);
    result
}

/// Calls `0x80A06890`.
///
/// # Original (untabled)
/// - Address: `0x80A06CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a06890_80a06ca0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_6890usize), arg3);
    result
}

/// Calls `0x80A06800`.
///
/// # Original (untabled)
/// - Address: `0x80A06CB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a06800_80a06cb0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_6800usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A06CC0` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_802dca98_80a06cc0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x74C) as u32) != 0 {
            call4(0x802D_CA98, (this + 0x74C) as u32, platform::rel(0x80A0_5F40u32), 0x14, 0x80);
        }
        if (this as u32) != 0 {
            if ((this + 0x5BC) as u32) != 0 {
                write_u32(this + 0x5BC, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5BC) as u32, 0x8032_9958);
                if ((this + 0x5BC) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5BC) as u32, 0);
                }
            }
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

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A06ED0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a06ed0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A06FA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a07080_80a06fa0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A0_7080usize), field_30);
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
/// - Address: `0x80A071F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a071f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A073D0` (`d_enemiesNP`), 360 bytes.
pub unsafe fn step_through_80a07580_80a073d0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, (field_4 & 3) as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2A8) as usize;
    let result = call1(method_2, this as u32);
    write_u32(this + 0x740, result);
    call1(platform::rel(0x80A0_7580usize), this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x29C) as usize;
    call1(method, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_AAE8usize));
    let field_7f4d5528 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B2_AAD8u32))) as usize) as i16 as u32;
    let global_2 = read_f32(platform::rel(0x80B2_AAECusize));
    let field_7f4d5520 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B2_AAE0u32))) as usize) as i16 as u32;
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xB4, global_2);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, field_7f4d5528 as u16);
    write_u16(this + 0x624, 0);
    write_u16(this + 0x626, 0);
    write_u16(this + 0x628, field_7f4d5520 as u16);
    if field_348 <= 1 {
        let global_3 = read_f32(platform::rel(0x80B2_AAF0usize));
        let method_call = platform::guest_fn!(0x8016_7B20, fn(u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x588) as u32, 0, field_7f4d5528, field_348, global_3);
    } else {
        let method_call = platform::guest_fn!(0x8016_7B20, fn(u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x588) as u32, 0, field_7f4d5528, field_348, global);
    }
    let global_4 = read_f32(platform::rel(0x80B2_AAF4usize));
    let global_5 = read_f32(platform::rel(0x80B2_AAF8usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x62C) as u32, this as u32, 0, 0, 0, 1, 0, 0, global_4, global_5, global_5, global_4);
    call1(0x8007_F900, (this + 0x62C) as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_AAB0u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x298) as usize;
    call1(method_4, this as u32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_4 + 0x2A4) as usize;
    call1(method_3, this as u32);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A07540` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a07540() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A07550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a07550() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A07560` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a07560(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_E994u32));
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A07840` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a07840() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A07850` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8007fda0_80a07850(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x62C) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A0) as usize;
    let result_3 = call1(method, this as u32);
    if result_3 != 0 {
        let field_0 = read_u32(this);
        let global = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call5(0x8019_9390, global, 0x2F8, field_0, stack as u32, 0);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A07930` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80a07ab0_80a07930(this: usize) -> u32 {
    call1(platform::rel(0x80A0_7AB0usize), this as u32);
    call1(platform::rel(0x80A0_7BA0usize), this as u32);
    call1(platform::rel(0x80A0_7C80usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2A0) as usize;
    let result_4 = call1(method, this as u32);
    let chosen: u32;
    if result_4 != 0 {
        call1(platform::rel(0x80A0_79A0usize), this as u32);
        let result_6 = call1(platform::rel(0x80A0_7A30usize), this as u32);
        chosen = result_6;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Stores 4 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80A07C90` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_164_80a07c90(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4d54f0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_AB10u32))) as usize);
    let field_7f4d5500 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_AB00u32))) as usize);
    let field_7f4d54d0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_AB30u32))) as usize);
    let field_7f4d54e0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_AB20u32))) as usize);
    write_f32(this + 0x164, field_7f4d5500);
    write_f32(this + 0x168, field_7f4d54f0);
    write_f32(this + 0x16C, field_7f4d54e0);
    write_f32(this + 0x170, field_7f4d54d0);
    field_7f4d54f0
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80A07CE0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_slot_3f4_80a07ce0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c.wrapping_add(0xFF) & 0xFF > 1 {
        return field_38c;
    }
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, object_4 as u32, field_4, 0);
    result
}

/// Calls `0x80167B20`.
///
/// # Original (untabled)
/// - Address: `0x80A07D20` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_80167b20_80a07d20(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_AAF0usize));
    let method_call = platform::guest_fn!(0x8016_7B20, fn(u32, u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x5F8), 0, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A07D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a07d40() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A07D50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80a07d50(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let method = read_u32(object_5f8 + 0x14) as usize;
    let result = call1(method, (this + 0x5F8) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A07D60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a07d60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A07D70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a07d70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A07D80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a07d80() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A07D90` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8016d4b0_80a07d90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x86C) as u32) != 0 {
            write_u32(this + 0x86C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x86C) as u32, 0x8032_9958);
            if ((this + 0x86C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x86C) as u32, 0);
            }
        }
        if ((this + 0x744) as u32) != 0 {
            write_u32(this + 0x744, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x744) as u32, 0x8032_9958);
            if ((this + 0x744) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x744) as u32, 0);
            }
        }
        call2(0x8007_F810, (this + 0x62C) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x5F8) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x5B4) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x588) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A07EA0` (`d_enemiesNP`), 536 bytes.
pub unsafe fn step_through_80a073b0_80a07ea0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_AAF8usize));
    let global_2 = read_f32(platform::rel(0x80B2_AAF0usize));
    let global_3 = read_f32(platform::rel(0x80B2_AAF4usize));
    let global_4 = read_u32(platform::rel(0x80B3_4208usize));
    let global_5 = read_u32(platform::rel(0x80B3_420Cusize));
    let global_6 = read_u32(platform::rel(0x80B3_4210usize));
    let global_7 = read_u32(platform::rel(0x80B3_4214usize));
    let global_8 = read_u32(platform::rel(0x80B3_4218usize));
    let global_9 = read_u32(platform::rel(0x80B3_421Cusize));
    let global_10 = read_u32(platform::rel(0x80B3_4220usize));
    let global_11 = read_u32(platform::rel(0x80B3_4224usize));
    let global_12 = read_u32(platform::rel(0x80B3_4228usize));
    write_f32(platform::rel(0x80B6_E928usize), global);
    write_f32(platform::rel(0x80B6_E92Cusize), global_2);
    write_f32(platform::rel(0x80B6_E930usize), global_3);
    write_f32(platform::rel(0x80B6_E934usize), global_2);
    write_f32(platform::rel(0x80B6_E938usize), global_2);
    write_f32(platform::rel(0x80B6_E93Cusize), global);
    write_f32(platform::rel(0x80B6_E940usize), global_2);
    write_f32(platform::rel(0x80B6_E944usize), global_3);
    write_u32(stack + 0x24, global_4);
    write_u32(stack + 0x28, global_5);
    write_u32(stack + 0x2C, global_6);
    write_u32(stack + 0x30, global_7);
    write_u32(stack + 0x34, global_8);
    write_u32(stack + 0x38, global_9);
    write_u32(stack + 0x3C, global_10);
    write_u32(stack + 0x40, global_11);
    write_u32(stack + 0x44, global_12);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_73B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(platform::rel(0x80B3_4220u32), global_11, global_10, global_9, global_8, global_7, global_6, global_5, global_2, global);
    call2(0x8015_F7C0, platform::rel(0x80B6_E954u32), platform::rel(0x80B3_4250u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_E960usize), local_44);
    write_u32(platform::rel(0x80B6_E964usize), local_48);
    write_u32(platform::rel(0x80B6_E968usize), local_4c);
    write_u32(platform::rel(0x80B6_E96Cusize), local_38);
    write_u32(platform::rel(0x80B6_E970usize), local_3c);
    write_u32(platform::rel(0x80B6_E974usize), local_40);
    write_u32(platform::rel(0x80B6_E978usize), local_2c);
    write_u32(platform::rel(0x80B6_E97Cusize), local_30);
    write_u32(platform::rel(0x80B6_E980usize), local_34);
    write_u32(platform::rel(0x80B6_E954usize), platform::rel(0x80B3_4288u32));
    write_u32(platform::rel(0x80B6_E984usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E954u32), platform::rel(0x80A0_8120u32), platform::rel(0x80B6_E948u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_13 = read_u32(platform::rel(0x80B3_422Cusize));
    let global_14 = read_u32(platform::rel(0x80B3_4230usize));
    let global_15 = read_u32(platform::rel(0x80B3_4234usize));
    let global_16 = read_u32(platform::rel(0x80B3_4238usize));
    let global_17 = read_u32(platform::rel(0x80B3_423Cusize));
    let global_18 = read_u32(platform::rel(0x80B3_4240usize));
    let global_19 = read_u32(platform::rel(0x80B3_4244usize));
    let global_20 = read_u32(platform::rel(0x80B3_4248usize));
    let global_21 = read_u32(platform::rel(0x80B3_424Cusize));
    write_u32(stack, global_13);
    write_u32(stack + 4, global_14);
    write_u32(stack + 8, global_15);
    write_u32(stack + 0xC, global_16);
    write_u32(stack + 0x10, global_17);
    write_u32(stack + 0x14, global_18);
    write_u32(stack + 0x18, global_19);
    write_u32(stack + 0x1C, global_20);
    write_u32(stack + 0x20, global_21);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_73C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B3_4244u32), global_20, global_19, global_18, global_17, global_16, global_15, global_14);
    call2(0x8015_F7C0, platform::rel(0x80B6_E994u32), platform::rel(0x80B3_426Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_E9A0usize), local_20);
    write_u32(platform::rel(0x80B6_E9A4usize), local_24);
    write_u32(platform::rel(0x80B6_E9A8usize), local_28);
    write_u32(platform::rel(0x80B6_E9ACusize), local_14);
    write_u32(platform::rel(0x80B6_E9B0usize), local_18);
    write_u32(platform::rel(0x80B6_E9B4usize), local_1c);
    write_u32(platform::rel(0x80B6_E9B8usize), local_8);
    write_u32(platform::rel(0x80B6_E9BCusize), local_c);
    write_u32(platform::rel(0x80B6_E9C0usize), local_10);
    write_u32(platform::rel(0x80B6_E994usize), platform::rel(0x80B3_4288u32));
    write_u32(platform::rel(0x80B6_E9C4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B6_E994u32), platform::rel(0x80A0_8120u32), platform::rel(0x80B6_E988u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A080C0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a080c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A08180` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a08260_80a08180(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A0_8260usize), field_30);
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
/// - Address: `0x80A083D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a083d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A08530` (`d_enemiesNP`), 404 bytes.
pub unsafe fn step_through_80a086d0_80a08530(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80A0_86D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_AB48usize));
    write_u16(this + 0x55E, 0);
    let global_2 = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_u16(this + 0x560, 0);
    let global_3 = read_f32(platform::rel(0x80B2_AB50usize));
    write_u16(this + 0x562, 0);
    write_u16(this + 0x564, 0);
    write_u32(this + 0x568, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x100, 0x4000);
    write_f32(stack, global_2);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let result_2 = method_call(field_38f, stack as u32, field_ac, fsubs(f64::from(field_b0), f64::from(global_3)));
    let chosen: u32;
    if result_2 == 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        let local_8 = read_f32(stack);
        let global_4 = read_f32(platform::rel(0x80B2_AB4Cusize));
        let global_5 = read_f32(platform::rel(0x80B2_AB54usize));
        let global_6 = read_f32(platform::rel(0x80B2_AB58usize));
        write_f32(this + 0x550, local_8);
        let global_7 = read_f32(platform::rel(0x80B2_AB50usize));
        write_f32(this + 0x318, global_5);
        let global_8 = read_f32(platform::rel(0x80B2_AB5Cusize));
        write_f32(this + 0x320, global_4);
        let global_9 = read_f32(platform::rel(0x80B2_AB60usize));
        write_f32(this + 0x324, global_4);
        let global_10 = read_f32(platform::rel(0x80B2_AB64usize));
        write_f32(this + 0x31C, global_6);
        let global_11 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x5C2, global_11 as u8);
        let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x578) as u32, this as u32, 0, 1, 0, global_4, global_7, global_8, global_9, global_10);
        write_u32(this + 0x5B4, 0x0004_0006);
        call2(0x800D_AE80, (this + 0x578) as u32, 0x0004_0000);
        let global_12 = read_f32(platform::rel(0x80B2_AB4Cusize));
        let global_13 = read_f32(platform::rel(0x80B2_AB50usize));
        let global_14 = read_f32(platform::rel(0x80B2_AB68usize));
        write_f32(this + 0x320, global_12);
        let field_4 = read_u32(this + 4);
        write_f32(this + 0x324, global_13);
        write_f32(this + 0x11C, global_14);
        let pointer = read_u32(0x8042_A100) as usize;
        let field_8c0 = read_f32(pointer + 0x8C0);
        write_f32(this + 0xE8, field_8c0);
        let pointer_2 = read_u32(0x8042_A100) as usize;
        let field_8c0_2 = read_f32(pointer_2 + 0x8C0);
        write_f32(this + 0xF4, field_8c0_2);
        if field_4 & 0x8000_0000 != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B6_E9D8u32), global_13, global_12);
        } else {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B6_EA18u32), global_13, global_12);
        }
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A08C80` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a08c80(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A08EE0` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_80076530_80a08ee0(this: usize, arg4: usize, value1: f32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_f32(arg4 + 4);
    let global = read_f32(platform::rel(0x80B2_AB74usize));
    let field_0 = read_f32(arg4);
    write_f32(stack + 0x20, field_0);
    write_f32(stack + 0x24, field_4);
    write_f32(stack + 0x28, global);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let field_2d1 = u32::from(read_u8(this + 0x2D1));
    let method_call = platform::guest_fn!(0x8007_6530, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(field_38f, field_2d1, 0, field_0, field_4, field_0);
    let field_38f_2 = u32::from(read_u8(this + 0x38F));
    write_f32(stack + 0x14, value1);
    let global_2 = read_u32(0x8042_9EE8);
    write_f32(stack + 0x18, value1);
    write_f32(stack + 0x1C, value1);
    write_f32(stack + 8, value1);
    write_f32(stack + 0xC, value1);
    write_f32(stack + 0x10, value1);
    call5(0x8009_29F0, global_2, (stack + 0x20) as u32, (field_38f_2 << 16) | 1, 0xFFFF_FFFF, (stack + 8) as u32);
    let global_3 = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (stack + 0x20) as u32);
    let result_4 = call4(0x8019_8C30, global_3, 0x282, stack as u32, 0);
    result_4
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A08FC0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_ec_80a08fc0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x558, global);
    write_f32(this + 0x554, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A08FE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a08fe0() {
}

/// Stores 4 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A09070` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_ec_80a09070(this: usize) -> f32 {
    let field_550 = read_f32(this + 0x550);
    let global = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x558, global);
    write_f32(this + 0x554, global);
    write_f32(this + 0xB0, field_550);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A09090` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a09090() {
}

/// Stores 3 fields, starting at `+0x558`.
///
/// # Original (untabled)
/// - Address: `0x80A09160` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_558_80a09160(this: usize) {
    let field_567 = u32::from(read_u8(this + 0x567));
    if field_567 == 3 {
        let global = read_f32(platform::rel(0x80B2_AB88usize));
        write_f32(this + 0x558, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_AB8Cusize));
        write_f32(this + 0x558, global_2);
    }
    let global_3 = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0xEC, global_3);
}

/// Stores to `+0x558`.
///
/// # Original (untabled)
/// - Address: `0x80A091A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_558_80a091a0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0x558, global);
}

/// Stores 4 fields, starting at `+0x558`.
///
/// # Original (untabled)
/// - Address: `0x80A092B0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn copy_into_558_80a092b0(this: usize) {
    let field_567 = u32::from(read_u8(this + 0x567));
    if (field_567 as i8 as u32) == 3 {
        let global = read_f32(platform::rel(0x80B2_AB90usize));
        write_f32(this + 0x558, global);
    } else {
        if (field_567 as i8 as u32) == 0 {
            let global_2 = read_f32(platform::rel(0x80B2_AB94usize));
            write_f32(this + 0x558, global_2);
        } else {
            let global_3 = read_f32(platform::rel(0x80B2_AB48usize));
            write_f32(this + 0x558, global_3);
        }
    }
    let global_4 = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0xEC, global_4);
}

/// Stores to `+0x558`.
///
/// # Original (untabled)
/// - Address: `0x80A09300` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_558_80a09300(this: usize) {
    let global = read_f32(platform::rel(0x80B2_AB4Cusize));
    write_f32(this + 0x558, global);
}

/// Stores 2 fields, starting at `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80A09430` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_554_80a09430(this: usize) {
    let global = read_f32(platform::rel(0x80B2_AB90usize));
    write_f32(this + 0x554, global);
    write_u32(this + 0x56C, 0);
}

/// Writes fixed values, starting at `+0x56C`.
///
/// # Original (untabled)
/// - Address: `0x80A09450` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_56c_80a09450(this: usize) {
    write_u32(this + 0x56C, 0);
}

/// Writes fixed values, starting at `+0x55C`.
///
/// # Original (untabled)
/// - Address: `0x80A095C0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_55c_80a095c0(this: usize) {
    write_u16(this + 0x55C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A095D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a095d0() {
}

/// Stores to `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80A09630` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_554_80a09630(this: usize) {
    let global = read_f32(platform::rel(0x80B2_ABA4usize));
    write_f32(this + 0x554, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A09640` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a09640() {
}

/// Stores to `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80A09770` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_554_80a09770(this: usize) {
    let global = read_f32(platform::rel(0x80B2_ABB4usize));
    write_f32(this + 0x554, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A09780` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a09780() {
}

/// Stores 6 fields, starting at `+0x566`.
///
/// # Original (untabled)
/// - Address: `0x80A097F0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn copy_into_566_80a097f0(this: usize) -> f32 {
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80B2_ABBCusize));
    if field_ec >= global {
        write_u8(this + 0x566, 4);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_AB48usize));
        if field_ec >= global_2 {
            write_u8(this + 0x566, 3);
        } else {
            let global_3 = read_f32(platform::rel(0x80B2_ABC0usize));
            if field_ec > global_3 {
                write_u8(this + 0x566, 2);
            } else {
                write_u8(this + 0x566, 1);
            }
        }
    }
    let field_ec_2 = read_f32(this + 0xEC);
    let global_4 = read_f32(platform::rel(0x80B2_ABA8usize));
    let global_5 = read_f32(platform::rel(0x80B2_ABC4usize));
    write_f32(this + 0x554, global_5);
    write_f32(this + 0xEC, (f64::from(field_ec_2) * f64::from(global_4)) as f32);
    (f64::from(field_ec_2) * f64::from(global_4)) as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A09870` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a09870() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A099B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a099b0() {
}

/// Writes fixed values, starting at `+0x567`.
///
/// # Original (untabled)
/// - Address: `0x80A099C0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_567_80a099c0(this: usize) {
    write_u8(this + 0x567, 3);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A099D0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_8006cde0_80a099d0(this: usize) -> u32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_550 = read_f32(this + 0x550);
    if field_b0 < field_550 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result = method_call(this as u32, platform::rel(0x80B6_EA98u32), field_b0);
        return result;
    }
    let method_call = platform::guest_fn!(0x8006_CDE0, fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_b0);
    result_2
}

/// Calls `0x80A08CE0`.
///
/// # Original (untabled)
/// - Address: `0x80A09A00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a08ce0_80a09a00(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_8CE0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A09A10` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_80a09a10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x578) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x578), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A09AA0` (`d_enemiesNP`), 1952 bytes.
pub unsafe fn step_through_8015f7c0_80a09aa0() -> u32 {
    // The original's frame of 0x190 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 98]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_45A0usize));
    let global_2 = read_u32(platform::rel(0x80B3_45A4usize));
    let global_3 = read_u32(platform::rel(0x80B3_45A8usize));
    let global_4 = read_u32(platform::rel(0x80B3_45ACusize));
    let global_5 = read_u32(platform::rel(0x80B3_45B0usize));
    let global_6 = read_u32(platform::rel(0x80B3_45B4usize));
    let global_7 = read_u32(platform::rel(0x80B3_45B8usize));
    let global_8 = read_u32(platform::rel(0x80B3_45BCusize));
    let global_9 = read_u32(platform::rel(0x80B3_45C0usize));
    write_u32(stack + 0x144, global);
    write_u32(stack + 0x148, global_2);
    write_u32(stack + 0x14C, global_3);
    write_u32(stack + 0x150, global_4);
    write_u32(stack + 0x154, global_5);
    write_u32(stack + 0x158, global_6);
    write_u32(stack + 0x15C, global_7);
    write_u32(stack + 0x160, global_8);
    write_u32(stack + 0x164, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E9D8u32), platform::rel(0x80B3_4708u32), platform::rel(0x80B3_45B8u32), global_8, global_7, global_6, global_5, global_4);
    let local_164 = read_u32(stack + 0x15C);
    let local_168 = read_u32(stack + 0x160);
    let local_16c = read_u32(stack + 0x164);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_160 = read_u32(stack + 0x158);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    let local_154 = read_u32(stack + 0x14C);
    write_u32(platform::rel(0x80B6_E9D8usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_E9E4usize), local_164);
    write_u32(platform::rel(0x80B6_E9E8usize), local_168);
    write_u32(platform::rel(0x80B6_E9ECusize), local_16c);
    write_u32(platform::rel(0x80B6_E9F0usize), local_158);
    write_u32(platform::rel(0x80B6_E9F4usize), local_15c);
    write_u32(platform::rel(0x80B6_E9F8usize), local_160);
    write_u32(platform::rel(0x80B6_E9FCusize), local_14c);
    write_u32(platform::rel(0x80B6_EA00usize), local_150);
    write_u32(platform::rel(0x80B6_EA04usize), local_154);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_E9D8u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_E9C8u32), local_150, local_14c, local_160, local_15c, local_158);
    let global_10 = read_u32(platform::rel(0x80B3_45C4usize));
    let global_11 = read_u32(platform::rel(0x80B3_45C8usize));
    let global_12 = read_u32(platform::rel(0x80B3_45CCusize));
    let global_13 = read_u32(platform::rel(0x80B3_45D0usize));
    let global_14 = read_u32(platform::rel(0x80B3_45D4usize));
    let global_15 = read_u32(platform::rel(0x80B3_45D8usize));
    let global_16 = read_u32(platform::rel(0x80B3_45DCusize));
    let global_17 = read_u32(platform::rel(0x80B3_45E0usize));
    let global_18 = read_u32(platform::rel(0x80B3_45E4usize));
    write_u32(stack + 0x120, global_10);
    write_u32(stack + 0x124, global_11);
    write_u32(stack + 0x128, global_12);
    write_u32(stack + 0x12C, global_13);
    write_u32(stack + 0x130, global_14);
    write_u32(stack + 0x134, global_15);
    write_u32(stack + 0x138, global_16);
    write_u32(stack + 0x13C, global_17);
    write_u32(stack + 0x140, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA18u32), platform::rel(0x80B3_4724u32), platform::rel(0x80B3_45DCu32), global_17, global_16, global_15, global_14, global_13);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B6_EA18usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EA24usize), local_140);
    write_u32(platform::rel(0x80B6_EA28usize), local_144);
    write_u32(platform::rel(0x80B6_EA2Cusize), local_148);
    write_u32(platform::rel(0x80B6_EA30usize), local_134);
    write_u32(platform::rel(0x80B6_EA34usize), local_138);
    write_u32(platform::rel(0x80B6_EA38usize), local_13c);
    write_u32(platform::rel(0x80B6_EA3Cusize), local_128);
    write_u32(platform::rel(0x80B6_EA40usize), local_12c);
    write_u32(platform::rel(0x80B6_EA44usize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA18u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EA08u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_19 = read_u32(platform::rel(0x80B3_45E8usize));
    let global_20 = read_u32(platform::rel(0x80B3_45ECusize));
    let global_21 = read_u32(platform::rel(0x80B3_45F0usize));
    let global_22 = read_u32(platform::rel(0x80B3_45F4usize));
    let global_23 = read_u32(platform::rel(0x80B3_45F8usize));
    let global_24 = read_u32(platform::rel(0x80B3_45FCusize));
    let global_25 = read_u32(platform::rel(0x80B3_4600usize));
    let global_26 = read_u32(platform::rel(0x80B3_4604usize));
    let global_27 = read_u32(platform::rel(0x80B3_4608usize));
    write_u32(stack + 0xFC, global_19);
    write_u32(stack + 0x100, global_20);
    write_u32(stack + 0x104, global_21);
    write_u32(stack + 0x108, global_22);
    write_u32(stack + 0x10C, global_23);
    write_u32(stack + 0x110, global_24);
    write_u32(stack + 0x114, global_25);
    write_u32(stack + 0x118, global_26);
    write_u32(stack + 0x11C, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA58u32), platform::rel(0x80B3_4740u32), platform::rel(0x80B3_4600u32), global_26, global_25, global_24, global_23, global_22);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B6_EA58usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EA64usize), local_11c);
    write_u32(platform::rel(0x80B6_EA68usize), local_120);
    write_u32(platform::rel(0x80B6_EA6Cusize), local_124);
    write_u32(platform::rel(0x80B6_EA70usize), local_110);
    write_u32(platform::rel(0x80B6_EA74usize), local_114);
    write_u32(platform::rel(0x80B6_EA78usize), local_118);
    write_u32(platform::rel(0x80B6_EA7Cusize), local_104);
    write_u32(platform::rel(0x80B6_EA80usize), local_108);
    write_u32(platform::rel(0x80B6_EA84usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA58u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EA48u32), local_108, local_104, local_118, local_114, local_110);
    let global_28 = read_u32(platform::rel(0x80B3_460Cusize));
    let global_29 = read_u32(platform::rel(0x80B3_4610usize));
    let global_30 = read_u32(platform::rel(0x80B3_4614usize));
    let global_31 = read_u32(platform::rel(0x80B3_4618usize));
    let global_32 = read_u32(platform::rel(0x80B3_461Cusize));
    let global_33 = read_u32(platform::rel(0x80B3_4620usize));
    let global_34 = read_u32(platform::rel(0x80B3_4624usize));
    let global_35 = read_u32(platform::rel(0x80B3_4628usize));
    let global_36 = read_u32(platform::rel(0x80B3_462Cusize));
    write_u32(stack + 0xD8, global_28);
    write_u32(stack + 0xDC, global_29);
    write_u32(stack + 0xE0, global_30);
    write_u32(stack + 0xE4, global_31);
    write_u32(stack + 0xE8, global_32);
    write_u32(stack + 0xEC, global_33);
    write_u32(stack + 0xF0, global_34);
    write_u32(stack + 0xF4, global_35);
    write_u32(stack + 0xF8, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA98u32), platform::rel(0x80B3_475Cu32), platform::rel(0x80B3_4624u32), global_35, global_34, global_33, global_32, global_31);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B6_EA98usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EAA4usize), local_f8);
    write_u32(platform::rel(0x80B6_EAA8usize), local_fc);
    write_u32(platform::rel(0x80B6_EAACusize), local_100);
    write_u32(platform::rel(0x80B6_EAB0usize), local_ec);
    write_u32(platform::rel(0x80B6_EAB4usize), local_f0);
    write_u32(platform::rel(0x80B6_EAB8usize), local_f4);
    write_u32(platform::rel(0x80B6_EABCusize), local_e0);
    write_u32(platform::rel(0x80B6_EAC0usize), local_e4);
    write_u32(platform::rel(0x80B6_EAC4usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EA98u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EA88u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_37 = read_u32(platform::rel(0x80B3_4630usize));
    let global_38 = read_u32(platform::rel(0x80B3_4634usize));
    let global_39 = read_u32(platform::rel(0x80B3_4638usize));
    let global_40 = read_u32(platform::rel(0x80B3_463Cusize));
    let global_41 = read_u32(platform::rel(0x80B3_4640usize));
    let global_42 = read_u32(platform::rel(0x80B3_4644usize));
    let global_43 = read_u32(platform::rel(0x80B3_4648usize));
    let global_44 = read_u32(platform::rel(0x80B3_464Cusize));
    let global_45 = read_u32(platform::rel(0x80B3_4650usize));
    write_u32(stack + 0xB4, global_37);
    write_u32(stack + 0xB8, global_38);
    write_u32(stack + 0xBC, global_39);
    write_u32(stack + 0xC0, global_40);
    write_u32(stack + 0xC4, global_41);
    write_u32(stack + 0xC8, global_42);
    write_u32(stack + 0xCC, global_43);
    write_u32(stack + 0xD0, global_44);
    write_u32(stack + 0xD4, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EAD8u32), platform::rel(0x80B3_4778u32), platform::rel(0x80B3_4648u32), global_44, global_43, global_42, global_41, global_40);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B6_EAD8usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EAE4usize), local_d4);
    write_u32(platform::rel(0x80B6_EAE8usize), local_d8);
    write_u32(platform::rel(0x80B6_EAECusize), local_dc);
    write_u32(platform::rel(0x80B6_EAF0usize), local_c8);
    write_u32(platform::rel(0x80B6_EAF4usize), local_cc);
    write_u32(platform::rel(0x80B6_EAF8usize), local_d0);
    write_u32(platform::rel(0x80B6_EAFCusize), local_bc);
    write_u32(platform::rel(0x80B6_EB00usize), local_c0);
    write_u32(platform::rel(0x80B6_EB04usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EAD8u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EAC8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_46 = read_u32(platform::rel(0x80B3_4654usize));
    let global_47 = read_u32(platform::rel(0x80B3_4658usize));
    let global_48 = read_u32(platform::rel(0x80B3_465Cusize));
    let global_49 = read_u32(platform::rel(0x80B3_4660usize));
    let global_50 = read_u32(platform::rel(0x80B3_4664usize));
    let global_51 = read_u32(platform::rel(0x80B3_4668usize));
    let global_52 = read_u32(platform::rel(0x80B3_466Cusize));
    let global_53 = read_u32(platform::rel(0x80B3_4670usize));
    let global_54 = read_u32(platform::rel(0x80B3_4674usize));
    write_u32(stack + 0x90, global_46);
    write_u32(stack + 0x94, global_47);
    write_u32(stack + 0x98, global_48);
    write_u32(stack + 0x9C, global_49);
    write_u32(stack + 0xA0, global_50);
    write_u32(stack + 0xA4, global_51);
    write_u32(stack + 0xA8, global_52);
    write_u32(stack + 0xAC, global_53);
    write_u32(stack + 0xB0, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB18u32), platform::rel(0x80B3_4794u32), platform::rel(0x80B3_466Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B6_EB18usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EB24usize), local_b0);
    write_u32(platform::rel(0x80B6_EB28usize), local_b4);
    write_u32(platform::rel(0x80B6_EB2Cusize), local_b8);
    write_u32(platform::rel(0x80B6_EB30usize), local_a4);
    write_u32(platform::rel(0x80B6_EB34usize), local_a8);
    write_u32(platform::rel(0x80B6_EB38usize), local_ac);
    write_u32(platform::rel(0x80B6_EB3Cusize), local_98);
    write_u32(platform::rel(0x80B6_EB40usize), local_9c);
    write_u32(platform::rel(0x80B6_EB44usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB18u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EB08u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_55 = read_u32(platform::rel(0x80B3_4678usize));
    let global_56 = read_u32(platform::rel(0x80B3_467Cusize));
    let global_57 = read_u32(platform::rel(0x80B3_4680usize));
    let global_58 = read_u32(platform::rel(0x80B3_4684usize));
    let global_59 = read_u32(platform::rel(0x80B3_4688usize));
    let global_60 = read_u32(platform::rel(0x80B3_468Cusize));
    let global_61 = read_u32(platform::rel(0x80B3_4690usize));
    let global_62 = read_u32(platform::rel(0x80B3_4694usize));
    let global_63 = read_u32(platform::rel(0x80B3_4698usize));
    write_u32(stack + 0x6C, global_55);
    write_u32(stack + 0x70, global_56);
    write_u32(stack + 0x74, global_57);
    write_u32(stack + 0x78, global_58);
    write_u32(stack + 0x7C, global_59);
    write_u32(stack + 0x80, global_60);
    write_u32(stack + 0x84, global_61);
    write_u32(stack + 0x88, global_62);
    write_u32(stack + 0x8C, global_63);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB58u32), platform::rel(0x80B3_47B0u32), platform::rel(0x80B3_4690u32), global_62, global_61, global_60, global_59, global_58);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B6_EB58usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EB64usize), local_8c);
    write_u32(platform::rel(0x80B6_EB68usize), local_90);
    write_u32(platform::rel(0x80B6_EB6Cusize), local_94);
    write_u32(platform::rel(0x80B6_EB70usize), local_80);
    write_u32(platform::rel(0x80B6_EB74usize), local_84);
    write_u32(platform::rel(0x80B6_EB78usize), local_88);
    write_u32(platform::rel(0x80B6_EB7Cusize), local_74);
    write_u32(platform::rel(0x80B6_EB80usize), local_78);
    write_u32(platform::rel(0x80B6_EB84usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB58u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EB48u32), local_78, local_74, local_88, local_84, local_80);
    let global_64 = read_u32(platform::rel(0x80B3_469Cusize));
    let global_65 = read_u32(platform::rel(0x80B3_46A0usize));
    let global_66 = read_u32(platform::rel(0x80B3_46A4usize));
    let global_67 = read_u32(platform::rel(0x80B3_46A8usize));
    let global_68 = read_u32(platform::rel(0x80B3_46ACusize));
    let global_69 = read_u32(platform::rel(0x80B3_46B0usize));
    let global_70 = read_u32(platform::rel(0x80B3_46B4usize));
    let global_71 = read_u32(platform::rel(0x80B3_46B8usize));
    let global_72 = read_u32(platform::rel(0x80B3_46BCusize));
    write_u32(stack + 0x48, global_64);
    write_u32(stack + 0x4C, global_65);
    write_u32(stack + 0x50, global_66);
    write_u32(stack + 0x54, global_67);
    write_u32(stack + 0x58, global_68);
    write_u32(stack + 0x5C, global_69);
    write_u32(stack + 0x60, global_70);
    write_u32(stack + 0x64, global_71);
    write_u32(stack + 0x68, global_72);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB98u32), platform::rel(0x80B3_47CCu32), platform::rel(0x80B3_46B4u32), global_71, global_70, global_69, global_68, global_67);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_EB98usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EBA4usize), local_68);
    write_u32(platform::rel(0x80B6_EBA8usize), local_6c);
    write_u32(platform::rel(0x80B6_EBACusize), local_70);
    write_u32(platform::rel(0x80B6_EBB0usize), local_5c);
    write_u32(platform::rel(0x80B6_EBB4usize), local_60);
    write_u32(platform::rel(0x80B6_EBB8usize), local_64);
    write_u32(platform::rel(0x80B6_EBBCusize), local_50);
    write_u32(platform::rel(0x80B6_EBC0usize), local_54);
    write_u32(platform::rel(0x80B6_EBC4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EB98u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EB88u32), local_54, local_50, local_64, local_60, local_5c);
    let global_73 = read_u32(platform::rel(0x80B3_46C0usize));
    let global_74 = read_u32(platform::rel(0x80B3_46C4usize));
    let global_75 = read_u32(platform::rel(0x80B3_46C8usize));
    let global_76 = read_u32(platform::rel(0x80B3_46CCusize));
    let global_77 = read_u32(platform::rel(0x80B3_46D0usize));
    let global_78 = read_u32(platform::rel(0x80B3_46D4usize));
    let global_79 = read_u32(platform::rel(0x80B3_46D8usize));
    let global_80 = read_u32(platform::rel(0x80B3_46DCusize));
    let global_81 = read_u32(platform::rel(0x80B3_46E0usize));
    write_u32(stack + 0x24, global_73);
    write_u32(stack + 0x28, global_74);
    write_u32(stack + 0x2C, global_75);
    write_u32(stack + 0x30, global_76);
    write_u32(stack + 0x34, global_77);
    write_u32(stack + 0x38, global_78);
    write_u32(stack + 0x3C, global_79);
    write_u32(stack + 0x40, global_80);
    write_u32(stack + 0x44, global_81);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EBD8u32), platform::rel(0x80B3_47E8u32), platform::rel(0x80B3_46D8u32), global_80, global_79, global_78, global_77, global_76);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_EBD8usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EBE4usize), local_44);
    write_u32(platform::rel(0x80B6_EBE8usize), local_48);
    write_u32(platform::rel(0x80B6_EBECusize), local_4c);
    write_u32(platform::rel(0x80B6_EBF0usize), local_38);
    write_u32(platform::rel(0x80B6_EBF4usize), local_3c);
    write_u32(platform::rel(0x80B6_EBF8usize), local_40);
    write_u32(platform::rel(0x80B6_EBFCusize), local_2c);
    write_u32(platform::rel(0x80B6_EC00usize), local_30);
    write_u32(platform::rel(0x80B6_EC04usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EBD8u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EBC8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_82 = read_u32(platform::rel(0x80B3_46E4usize));
    let global_83 = read_u32(platform::rel(0x80B3_46E8usize));
    let global_84 = read_u32(platform::rel(0x80B3_46ECusize));
    let global_85 = read_u32(platform::rel(0x80B3_46F0usize));
    let global_86 = read_u32(platform::rel(0x80B3_46F4usize));
    let global_87 = read_u32(platform::rel(0x80B3_46F8usize));
    let global_88 = read_u32(platform::rel(0x80B3_46FCusize));
    let global_89 = read_u32(platform::rel(0x80B3_4700usize));
    let global_90 = read_u32(platform::rel(0x80B3_4704usize));
    write_u32(stack, global_82);
    write_u32(stack + 4, global_83);
    write_u32(stack + 8, global_84);
    write_u32(stack + 0xC, global_85);
    write_u32(stack + 0x10, global_86);
    write_u32(stack + 0x14, global_87);
    write_u32(stack + 0x18, global_88);
    write_u32(stack + 0x1C, global_89);
    write_u32(stack + 0x20, global_90);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EC18u32), platform::rel(0x80B3_4804u32), platform::rel(0x80B3_46FCu32), global_89, global_88, global_87, global_86, global_85);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_EC18usize), platform::rel(0x80B3_4820u32));
    write_u32(platform::rel(0x80B6_EC24usize), local_20);
    write_u32(platform::rel(0x80B6_EC28usize), local_24);
    write_u32(platform::rel(0x80B6_EC2Cusize), local_28);
    write_u32(platform::rel(0x80B6_EC30usize), local_14);
    write_u32(platform::rel(0x80B6_EC34usize), local_18);
    write_u32(platform::rel(0x80B6_EC38usize), local_1c);
    write_u32(platform::rel(0x80B6_EC3Cusize), global_82);
    write_u32(platform::rel(0x80B6_EC40usize), local_c);
    write_u32(platform::rel(0x80B6_EC44usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B6_EC18u32), platform::rel(0x80A0_A240u32), platform::rel(0x80B6_EC08u32), local_c, global_82, local_1c, local_18, local_14);
    result_20
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0A2A0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a0a2a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A0A330` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a0a330(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0A530` (`d_enemiesNP`), 400 bytes.
pub unsafe fn step_through_800709c0_80a0a530(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_AC30usize));
    let field_b0 = read_f32(this + 0xB0);
    let object_391 = u32::from(read_u8(this + 0x391));
    let field_ac = read_f32(this + 0xAC);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let field_7fbd44e8 = u32::from(read_u8(object_391.wrapping_sub(0x7FBD_44E8) as usize));
    let method_call = platform::guest_fn!(0x8007_09C0, fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call(field_38f, field_7fbd44e8, 0x859, field_ac, fadds(f64::from(global), f64::from(field_b0)));
    if result != 0 {
        write_u32(this + 0x750, 0);
        let result_2 = call1(0x800C_D250, result);
        if result_2 != 0 {
            write_u32(this + 0x750, 1);
        }
        let field_4fc = read_u32(this + 0x4FC);
        write_u32(this + 0x4FC, field_4fc | 0x0002_0000);
        call1(platform::rel(0x80A0_A6C0usize), this as u32);
        let global_2 = read_f32(platform::rel(0x80B2_AC34usize));
        write_u32(this + 0x744, (this + 0x54C) as u32);
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_2);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_ABD8u32));
        let global_3 = read_f32(platform::rel(0x80B2_AC38usize));
        let global_4 = read_f32(platform::rel(0x80B2_AC3Cusize));
        write_f32(this + 0xD0, global_3);
        write_f32(this + 0xD4, global_4);
        write_f32(this + 0xD8, global_3);
        let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32) -> u32);
        method_call((this + 0x148) as u32, global_3);
        write_u16(this + 0x100, 0x8000);
        write_u16(this + 0x102, 0x8000);
        write_u16(this + 0x104, 0);
        let result_6 = call3(0x8009_6240, this as u32, (this + 0xAC) as u32, 0xFFFF_8000);
        let field_4 = read_u32(this + 4);
        let global_5 = read_f32(platform::rel(0x80B2_AC38usize));
        let global_6 = read_f32(platform::rel(0x80B2_AC3Cusize));
        write_u8(this + 0x348, result_6 as u8);
        write_u32(this + 0x754, field_4 & 0xFF);
        write_u32(this + 0x758, (field_4 >> 8) & 1);
        write_f32(this + 0xE8, global_5);
        write_f32(this + 0xEC, global_5);
        write_f32(this + 0xF0, global_5);
        write_f32(this + 0x320, global_5);
        write_f32(this + 0x324, global_6);
        if (field_4 >> 8) & 1 == 0 {
            if field_4 & 0xFF != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
                method_call(this as u32, platform::rel(0x80B6_ED58u32), global_5);
                return 1;
            }
        }
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_EC58u32), global_5);
        return 1;
    }
    call1(0x8016_2510, this as u32);
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0AB20` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a0ab20(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0AB70` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_virtual_80a0ab70(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_5 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_5, result, platform::rel(0x80B6_EC58u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_6, result_3, platform::rel(0x80B6_ED58u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_9 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_9, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_7 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_7, result_5, platform::rel(0x80B6_EC98u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let object_58c = read_u32(this + 0x58C) as usize;
                let method_10 = read_u32(object_58c + 0x14) as usize;
                call1(method_10, (this + 0x58C) as u32);
                let field_750 = read_u32(this + 0x750);
                if field_750 != 0 {
                    let field_390 = u32::from(read_u8(this + 0x390));
                    if field_390 == 0 {
                        let object_69c = read_u32(this + 0x69C) as usize;
                        let method_2 = read_u32(object_69c + 0x14) as usize;
                        call1(method_2, (this + 0x69C) as u32);
                    }
                }
                return 1;
            }
        }
    }
    let object_54c = read_u32(this + 0x54C) as usize;
    let method_8 = read_u32(object_54c + 0x14) as usize;
    call1(method_8, (this + 0x54C) as u32);
    let field_750_2 = read_u32(this + 0x750);
    if field_750_2 != 0 {
        let field_390_2 = u32::from(read_u8(this + 0x390));
        if field_390_2 == 0 {
            let object_69c_2 = read_u32(this + 0x69C) as usize;
            let method = read_u32(object_69c_2 + 0x14) as usize;
            call1(method, (this + 0x69C) as u32);
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A0ACB0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a0acb0() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0ACC0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80a0b080_80a0acc0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B6_EC58u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x80B6_ED58u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_6, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_5 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_5, result_5, platform::rel(0x80B6_EC98u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let result_7 = call1(platform::rel(0x80A0_B080usize), this as u32);
                return result_7;
            }
        }
    }
    let result_8 = call1(platform::rel(0x80A0_ADC0usize), this as u32);
    result_8
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0AFF0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8006ced0_80a0aff0(arg3: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, (stack + 0xC) as u32, arg3);
    let local_14 = read_f32(stack + 0xC);
    call2(0x8006_CED0, stack as u32, arg3);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let chosen: u32;
    if local_14 < field_38 {
        chosen = 0;
    } else {
        chosen = ((u32::from(local_14 > fadds(f64::from(field_38), f64::from(field_40)))).leading_zeros()) >> 5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0B300` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_800964a0_80a0b300(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(arg5 + 4);
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result == 1 {
            let global = read_f32(platform::rel(0x80B2_AC38usize));
            write_f32(this + 0xE8, global);
            write_f32(this + 0xEC, global);
            write_f32(this + 0xF0, global);
            write_f32(stack, global);
            write_f32(stack + 4, global);
            let result_2 = call5(0x800A_0EA0, this as u32, field_4, stack as u32, 0x8035_7BB4, 1);
            return result_2;
        }
        if result != 3 {
            return result;
        }
        let result_3 = call3(0x800A_1190, this as u32, field_4, 1);
        chosen = result_3;
    } else {
        let result_4 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
        chosen = result_4;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0B3D0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800964a0_80a0b3d0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result != 1 {
            return result;
        }
        let result_2 = call2(0x800A_0FB0, arg3, field_4);
        chosen = result_2;
    } else {
        let result_3 = call3(0x8009_5C80, arg3, arg4, arg5 as u32);
        chosen = result_3;
    }
    chosen
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80A0B460` (`d_enemiesNP`), 32 bytes.
pub unsafe fn call_slot_3f4_80a0b460(arg3: u32, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, arg4 as u32, arg3, 0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0B480` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_800b8700_80a0b480(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_AC54usize));
    let global_2 = read_f32(platform::rel(0x80B2_AC58usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_AC5Cusize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_AC60usize));
    write_u32(stack + 0x20, 0);
    let global_5 = read_f32(platform::rel(0x80B2_AC38usize));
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
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, fadds(f64::from(global), f64::from(field_b4)));
    write_f32(stack, global_3);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_u32(stack + 0x18, 2);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x24, fadds(f64::from(global), f64::from(field_b4)));
    write_f32(stack + 0x28, global_3);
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
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, global_4, global_3, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, fadds(f64::from(global), f64::from(field_b4)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0BA70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0ba70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0BD10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0bd10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0BFD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0bfd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0C2C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0c2c0() {
}

/// Stores 2 fields, starting at `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A0C440` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_118_80a0c440(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_AC34usize));
    let global_2 = read_f32(platform::rel(0x80B2_ACA4usize));
    write_f32(this + 0x118, global);
    write_f32(this + 0x114, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0C460` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0c460() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C4C0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_8023a0b0_80a0c4c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B3_48E0u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x604) as u32, (this + 0x58C) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_AC64usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x58C) as u32, (this + 0x604) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_AC34usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x604) as u32, global_2);
    let result_5 = call1(0x800A_1470, this as u32);
    write_u32(this + 0x748, 0x15);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0C550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0c550() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C560` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_8006cde0_80a0c560(this: usize) -> u32 {
    let object_58c = read_u32(this + 0x58C) as usize;
    let method = read_u32(object_58c + 0x1C) as usize;
    call1(method, (this + 0x58C) as u32);
    let field_748 = read_u32(this + 0x748);
    write_u32(this + 0x748, field_748.wrapping_sub(1));
    if (field_748.wrapping_sub(1) as i32) > 0 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x300) as u16);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_AC34usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, global);
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen: u32;
    if field_45d != 0 {
        let field_459 = u32::from(read_u8(this + 0x459));
        if field_459 == 0 {
            let field_104 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104.wrapping_add(0x160) as u16);
            return field_104;
        }
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104_2.wrapping_sub(0x160) as u16);
        chosen = field_104_2;
    } else {
        let field_459_2 = u32::from(read_u8(this + 0x459));
        let chosen_2: u32;
        if field_459_2 == 0 {
            let field_104_3 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104_3.wrapping_add(0x1338) as u16);
            chosen_2 = field_104_3;
        } else {
            let field_104_4 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104_4.wrapping_sub(0x1338) as u16);
            chosen_2 = field_104_4;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C640` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8023a0b0_80a0c640(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80B3_48E0u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x604) as u32, (this + 0x58C) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_AC64usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x58C) as u32, (this + 0x604) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_AC34usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x604) as u32, global_2);
    call1(0x800A_16A0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    if field_348 == field_459 {
        write_u32(this + 0x748, 0x10);
        chosen = field_348;
    } else {
        write_u16(this + 0x100, 0xC000);
        write_u32(this + 0x748, 0x20);
        chosen = 0xFFFF_C000;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0C6F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0c6f0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C700` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_8006cde0_80a0c700(this: usize) -> u32 {
    let object_58c = read_u32(this + 0x58C) as usize;
    let method = read_u32(object_58c + 0x1C) as usize;
    call1(method, (this + 0x58C) as u32);
    let field_748 = read_u32(this + 0x748);
    write_u32(this + 0x748, field_748.wrapping_sub(1));
    if (field_748.wrapping_sub(1) as i32) > 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_459 = u32::from(read_u8(this + 0x459));
        if field_348 == field_459 {
            let field_100 = read_u16(this + 0x100) as i16 as u32;
            write_u16(this + 0x100, field_100.wrapping_add(0x400) as u16);
        } else {
            let field_100_2 = read_u16(this + 0x100) as i16 as u32;
            write_u16(this + 0x100, field_100_2.wrapping_sub(0x400) as u16);
        }
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_AC34usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, global);
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen: u32;
    if field_45d != 0 {
        let field_459_2 = u32::from(read_u8(this + 0x459));
        if field_459_2 == 0 {
            let field_104 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104.wrapping_add(0x160) as u16);
            return field_104;
        }
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104_2.wrapping_sub(0x160) as u16);
        chosen = field_104_2;
    } else {
        let field_459_3 = u32::from(read_u8(this + 0x459));
        let chosen_2: u32;
        if field_459_3 == 0 {
            let field_104_3 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104_3.wrapping_add(0x1338) as u16);
            chosen_2 = field_104_3;
        } else {
            let field_104_4 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104_4.wrapping_sub(0x1338) as u16);
            chosen_2 = field_104_4;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C800` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_virtual_80a0c800(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B6_EC58u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method, result_3, platform::rel(0x80B6_ED58u32));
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

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A0C8C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80a0c8c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C8D0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_8016d4b0_80a0c8d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x77C) as u32) != 0 {
            write_u32(this + 0x77C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x77C) as u32, 0x8032_9958);
            if ((this + 0x77C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x77C) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x718) as u32, 0xFFFF_FFFF);
        if ((this + 0x6DC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x6DC) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x69C) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x670) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x640) as u32, 0xFFFF_FFFF);
        if ((this + 0x604) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x604) as u32, 0);
        }
        if ((this + 0x5CC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x5CC) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x58C) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x54C) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0C9F0` (`d_enemiesNP`), 1432 bytes.
pub unsafe fn step_through_8015f7c0_80a0c9f0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_4B80usize));
    let global_2 = read_u32(platform::rel(0x80B3_4B84usize));
    let global_3 = read_u32(platform::rel(0x80B3_4B88usize));
    let global_4 = read_u32(platform::rel(0x80B3_4B8Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_4B90usize));
    let global_6 = read_u32(platform::rel(0x80B3_4B94usize));
    let global_7 = read_u32(platform::rel(0x80B3_4B98usize));
    let global_8 = read_u32(platform::rel(0x80B3_4B9Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_4BA0usize));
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
    method_call(platform::rel(0x80B6_EC58u32), platform::rel(0x80B3_4C7Cu32), platform::rel(0x80B3_4B98u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B6_EC58usize), platform::rel(0x80B3_4D78u32));
    write_u32(platform::rel(0x80B6_EC64usize), local_f8);
    write_u32(platform::rel(0x80B6_EC68usize), local_fc);
    write_u32(platform::rel(0x80B6_EC6Cusize), local_100);
    write_u32(platform::rel(0x80B6_EC70usize), local_ec);
    write_u32(platform::rel(0x80B6_EC74usize), local_f0);
    write_u32(platform::rel(0x80B6_EC78usize), local_f4);
    write_u32(platform::rel(0x80B6_EC7Cusize), local_e0);
    write_u32(platform::rel(0x80B6_EC80usize), local_e4);
    write_u32(platform::rel(0x80B6_EC84usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EC58u32), platform::rel(0x80A0_CF90u32), platform::rel(0x80B6_EC48u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x80B3_4BA4usize));
    let global_11 = read_u32(platform::rel(0x80B3_4BA8usize));
    let global_12 = read_u32(platform::rel(0x80B3_4BACusize));
    let global_13 = read_u32(platform::rel(0x80B3_4BB0usize));
    let global_14 = read_u32(platform::rel(0x80B3_4BB4usize));
    let global_15 = read_u32(platform::rel(0x80B3_4BB8usize));
    let global_16 = read_u32(platform::rel(0x80B3_4BBCusize));
    let global_17 = read_u32(platform::rel(0x80B3_4BC0usize));
    let global_18 = read_u32(platform::rel(0x80B3_4BC4usize));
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
    method_call(platform::rel(0x80B6_EC98u32), platform::rel(0x80B3_4C98u32), platform::rel(0x80B3_4BBCu32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B6_EC98usize), platform::rel(0x80B3_4D78u32));
    write_u32(platform::rel(0x80B6_ECA4usize), local_d4);
    write_u32(platform::rel(0x80B6_ECA8usize), local_d8);
    write_u32(platform::rel(0x80B6_ECACusize), local_dc);
    write_u32(platform::rel(0x80B6_ECB0usize), local_c8);
    write_u32(platform::rel(0x80B6_ECB4usize), local_cc);
    write_u32(platform::rel(0x80B6_ECB8usize), local_d0);
    write_u32(platform::rel(0x80B6_ECBCusize), local_bc);
    write_u32(platform::rel(0x80B6_ECC0usize), local_c0);
    write_u32(platform::rel(0x80B6_ECC4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EC98u32), platform::rel(0x80A0_CF90u32), platform::rel(0x80B6_EC88u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x80B3_4BC8usize));
    let global_20 = read_u32(platform::rel(0x80B3_4BCCusize));
    let global_21 = read_u32(platform::rel(0x80B3_4BD0usize));
    let global_22 = read_u32(platform::rel(0x80B3_4BD4usize));
    let global_23 = read_u32(platform::rel(0x80B3_4BD8usize));
    let global_24 = read_u32(platform::rel(0x80B3_4BDCusize));
    let global_25 = read_u32(platform::rel(0x80B3_4BE0usize));
    let global_26 = read_u32(platform::rel(0x80B3_4BE4usize));
    let global_27 = read_u32(platform::rel(0x80B3_4BE8usize));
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
    method_call(platform::rel(0x80B6_ECD8u32), platform::rel(0x80B3_4CB8u32), platform::rel(0x80B3_4BE0u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B6_ECD8usize), platform::rel(0x80B3_4D78u32));
    write_u32(platform::rel(0x80B6_ECE4usize), local_b0);
    write_u32(platform::rel(0x80B6_ECE8usize), local_b4);
    write_u32(platform::rel(0x80B6_ECECusize), local_b8);
    write_u32(platform::rel(0x80B6_ECF0usize), local_a4);
    write_u32(platform::rel(0x80B6_ECF4usize), local_a8);
    write_u32(platform::rel(0x80B6_ECF8usize), local_ac);
    write_u32(platform::rel(0x80B6_ECFCusize), local_98);
    write_u32(platform::rel(0x80B6_ED00usize), local_9c);
    write_u32(platform::rel(0x80B6_ED04usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_ECD8u32), platform::rel(0x80A0_CF90u32), platform::rel(0x80B6_ECC8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x80B3_4BECusize));
    let global_29 = read_u32(platform::rel(0x80B3_4BF0usize));
    let global_30 = read_u32(platform::rel(0x80B3_4BF4usize));
    let global_31 = read_u32(platform::rel(0x80B3_4BF8usize));
    let global_32 = read_u32(platform::rel(0x80B3_4BFCusize));
    let global_33 = read_u32(platform::rel(0x80B3_4C00usize));
    let global_34 = read_u32(platform::rel(0x80B3_4C04usize));
    let global_35 = read_u32(platform::rel(0x80B3_4C08usize));
    let global_36 = read_u32(platform::rel(0x80B3_4C0Cusize));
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
    method_call(platform::rel(0x80B6_ED18u32), platform::rel(0x80B3_4CD0u32), platform::rel(0x80B3_4C04u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B6_ED18usize), platform::rel(0x80B3_4D78u32));
    write_u32(platform::rel(0x80B6_ED24usize), local_8c);
    write_u32(platform::rel(0x80B6_ED28usize), local_90);
    write_u32(platform::rel(0x80B6_ED2Cusize), local_94);
    write_u32(platform::rel(0x80B6_ED30usize), local_80);
    write_u32(platform::rel(0x80B6_ED34usize), local_84);
    write_u32(platform::rel(0x80B6_ED38usize), local_88);
    write_u32(platform::rel(0x80B6_ED3Cusize), local_74);
    write_u32(platform::rel(0x80B6_ED40usize), local_78);
    write_u32(platform::rel(0x80B6_ED44usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_ED18u32), platform::rel(0x80A0_CF90u32), platform::rel(0x80B6_ED08u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x80B3_4C10usize));
    let global_38 = read_u32(platform::rel(0x80B3_4C14usize));
    let global_39 = read_u32(platform::rel(0x80B3_4C18usize));
    let global_40 = read_u32(platform::rel(0x80B3_4C1Cusize));
    let global_41 = read_u32(platform::rel(0x80B3_4C20usize));
    let global_42 = read_u32(platform::rel(0x80B3_4C24usize));
    let global_43 = read_u32(platform::rel(0x80B3_4C28usize));
    let global_44 = read_u32(platform::rel(0x80B3_4C2Cusize));
    let global_45 = read_u32(platform::rel(0x80B3_4C30usize));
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
    method_call(platform::rel(0x80B6_ED58u32), platform::rel(0x80B3_4CECu32), platform::rel(0x80B3_4C28u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_ED58usize), platform::rel(0x80B3_4D78u32));
    write_u32(platform::rel(0x80B6_ED64usize), local_68);
    write_u32(platform::rel(0x80B6_ED68usize), local_6c);
    write_u32(platform::rel(0x80B6_ED6Cusize), local_70);
    write_u32(platform::rel(0x80B6_ED70usize), local_5c);
    write_u32(platform::rel(0x80B6_ED74usize), local_60);
    write_u32(platform::rel(0x80B6_ED78usize), local_64);
    write_u32(platform::rel(0x80B6_ED7Cusize), local_50);
    write_u32(platform::rel(0x80B6_ED80usize), local_54);
    write_u32(platform::rel(0x80B6_ED84usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_ED58u32), platform::rel(0x80A0_CF90u32), platform::rel(0x80B6_ED48u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x80B3_4C34usize));
    let global_47 = read_u32(platform::rel(0x80B3_4C38usize));
    let global_48 = read_u32(platform::rel(0x80B3_4C3Cusize));
    let global_49 = read_u32(platform::rel(0x80B3_4C40usize));
    let global_50 = read_u32(platform::rel(0x80B3_4C44usize));
    let global_51 = read_u32(platform::rel(0x80B3_4C48usize));
    let global_52 = read_u32(platform::rel(0x80B3_4C4Cusize));
    let global_53 = read_u32(platform::rel(0x80B3_4C50usize));
    let global_54 = read_u32(platform::rel(0x80B3_4C54usize));
    write_u32(stack + 0x24, global_46);
    write_u32(stack + 0x28, global_47);
    write_u32(stack + 0x2C, global_48);
    write_u32(stack + 0x30, global_49);
    write_u32(stack + 0x34, global_50);
    write_u32(stack + 0x38, global_51);
    write_u32(stack + 0x3C, global_52);
    write_u32(stack + 0x40, global_53);
    write_u32(stack + 0x44, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_D060usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80B3_4C4Cu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B6_ED94u32), platform::rel(0x80B3_4D0Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_EDA0usize), local_44);
    write_u32(platform::rel(0x80B6_EDA4usize), local_48);
    write_u32(platform::rel(0x80B6_EDA8usize), local_4c);
    write_u32(platform::rel(0x80B6_EDACusize), local_38);
    write_u32(platform::rel(0x80B6_EDB0usize), local_3c);
    write_u32(platform::rel(0x80B6_EDB4usize), local_40);
    write_u32(platform::rel(0x80B6_EDB8usize), local_2c);
    write_u32(platform::rel(0x80B6_EDBCusize), local_30);
    write_u32(platform::rel(0x80B6_EDC0usize), local_34);
    write_u32(platform::rel(0x80B6_ED94usize), platform::rel(0x80B3_4D44u32));
    write_u32(platform::rel(0x80B6_EDC4usize), result_11);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_ED94u32), platform::rel(0x80A0_CFF0u32), platform::rel(0x80B6_ED88u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x80B3_4C58usize));
    let global_56 = read_u32(platform::rel(0x80B3_4C5Cusize));
    let global_57 = read_u32(platform::rel(0x80B3_4C60usize));
    let global_58 = read_u32(platform::rel(0x80B3_4C64usize));
    let global_59 = read_u32(platform::rel(0x80B3_4C68usize));
    let global_60 = read_u32(platform::rel(0x80B3_4C6Cusize));
    let global_61 = read_u32(platform::rel(0x80B3_4C70usize));
    let global_62 = read_u32(platform::rel(0x80B3_4C74usize));
    let global_63 = read_u32(platform::rel(0x80B3_4C78usize));
    write_u32(stack, global_55);
    write_u32(stack + 4, global_56);
    write_u32(stack + 8, global_57);
    write_u32(stack + 0xC, global_58);
    write_u32(stack + 0x10, global_59);
    write_u32(stack + 0x14, global_60);
    write_u32(stack + 0x18, global_61);
    write_u32(stack + 0x1C, global_62);
    write_u32(stack + 0x20, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_D050usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80B3_4C70u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80B6_EDD4u32), platform::rel(0x80B3_4D28u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_EDE0usize), local_20);
    write_u32(platform::rel(0x80B6_EDE4usize), local_24);
    write_u32(platform::rel(0x80B6_EDE8usize), local_28);
    write_u32(platform::rel(0x80B6_EDECusize), local_14);
    write_u32(platform::rel(0x80B6_EDF0usize), local_18);
    write_u32(platform::rel(0x80B6_EDF4usize), local_1c);
    write_u32(platform::rel(0x80B6_EDF8usize), local_8);
    write_u32(platform::rel(0x80B6_EDFCusize), local_c);
    write_u32(platform::rel(0x80B6_EE00usize), local_10);
    write_u32(platform::rel(0x80B6_EDD4usize), platform::rel(0x80B3_4D44u32));
    write_u32(platform::rel(0x80B6_EE04usize), result_14);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B6_EDD4u32), platform::rel(0x80A0_CFF0u32), platform::rel(0x80B6_EDC8u32), local_c, local_8, local_1c, local_18, local_14);
    result_16
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D070` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a0d150_80a0d070(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A0_D150usize), field_30);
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
/// - Address: `0x80A0D2C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a0d2c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D410` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_80a0ddd0_80a0d410(this: usize) -> u32 {
    call1(platform::rel(0x80A0_DDD0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_4DBCusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_ACD0u32), 0, platform::rel(0x80B2_ACDCu32));
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_ACE8u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_2 = read_f32(platform::rel(0x80B2_AD18usize));
    let global_3 = read_f32(platform::rel(0x80B2_AD10usize));
    let global_4 = read_f32(platform::rel(0x80B2_AD0Cusize));
    let global_5 = read_f32(platform::rel(0x80B2_AD14usize));
    write_u32(this + 0x518, 1);
    write_u8(this + 0x614, 0xFF);
    write_u16(this + 0x610, 0xFFFF);
    write_u8(this + 0x36D, 2);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global_2);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, 0xFFFF, 0xFFFF_FFFF, global_5, global_3, global_4);
    let global_6 = read_f32(platform::rel(0x80B2_ACC4usize));
    let global_7 = read_f32(platform::rel(0x80B2_ACC0usize));
    let field_7fbd3e5c = read_u16(((result_5.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    let global_8 = read_f32(platform::rel(0x80B2_ACCCusize));
    let global_9 = read_f32(platform::rel(0x80B2_ACC8usize));
    write_u8(this + 0x348, result_5 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_9);
    write_f32(this + 0x31C, global_8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B6_EE18u32), platform::rel(0x80B2_ACC0u32), global_9, global_6, global_7);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D550` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80064f50_80a0d550(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let global = read_f32(platform::rel(0x80B3_4DBCusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80076FB0`.
///
/// # Original (untabled)
/// - Address: `0x80A0D6C0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_80076fb0_80a0d6c0(this: usize) -> u32 {
    let field_610 = u32::from(read_u16(this + 0x610));
    if field_610 != 0xFFFF {
        let global = read_u32(0x8042_9DC0);
        call2(0x8007_6FB0, global, field_610);
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D700` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_800964a0_80a0d700(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result == 2 {
            let object_60 = read_u32(this + 0x60) as usize;
            let field_4 = read_u32(arg5 + 4);
            let method = read_u32(object_60 + 0x250) as usize;
            call2(method, this as u32, field_4);
        }
        let result_3 = call2(platform::rel(0x80A0_DCC0usize), this as u32, object_4 as u32);
        chosen = result_3;
    } else {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x6C) as usize;
        let result_4 = call1(method_3, object_4 as u32);
        let field_0 = u32::from(read_u8(result_4 as usize));
        write_u8(this + 0x614, field_0 as u8);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_3 + 0xD4) as usize;
        let result_5 = call2(method_2, this as u32, platform::rel(0x80B6_EE98u32));
        chosen = result_5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D7C0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_800964a0_80a0d7c0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call2(0x800A_0FB0, this as u32, object_4 as u32);
        chosen = result_2;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x6C) as usize;
        let result_3 = call1(method_2, object_4 as u32);
        let field_0 = u32::from(read_u8(result_3 as usize));
        write_u8(this + 0x614, field_0 as u8);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let result_4 = call2(method, this as u32, platform::rel(0x80B6_EE98u32));
        chosen = result_4;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0D850` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a0d850(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1F8, stack as u32, 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0DB90` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_800b8700_80a0db90(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_AD34usize));
    let global_2 = read_f32(platform::rel(0x80B2_AD30usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_7f4d52d8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_AD28u32))) as usize);
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B2_AD18usize));
    write_u32(stack + 0x1C, 0);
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
    write_f32(stack + 0xC, fadds(f64::from(field_ac), f64::from(field_7f4d52d8)));
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, fadds(f64::from(field_ac), f64::from(field_7f4d52d8)));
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
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, field_348 << 2, platform::rel(0x80B2_ACB8u32), global, fadds(f64::from(field_ac), f64::from(field_7f4d52d8)), fsubs(f64::from(field_b0), f64::from(global_2)), field_b0, field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80168FE0`.
///
/// # Original (untabled)
/// - Address: `0x80A0DCB0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80168fe0_80a0dcb0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_ACBCusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x584), global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0E210` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0e210() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A0E370` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_e8_80a0e370(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_AD18usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0E3A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0e3a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0E570` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0e570() {
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80A0E950` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a16a0_80a0e950(arg3: u32) -> u32 {
    let result = call1(0x800A_16A0, arg3);
    result
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A0E960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a0e960(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0E970` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_8006cde0_80a0e970(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d5294 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_AD6Cu32))) as usize) as i16 as u32;
        chosen = global;
        chosen_2 = 0u32.wrapping_sub(field_7f4d5294) as i16 as u32;
    } else {
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d5294_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_AD6Cu32))) as usize) as i16 as u32;
        chosen = 0u32.wrapping_sub(global_2) as i16 as u32;
        chosen_2 = field_7f4d5294_2;
    }
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen_3: u32;
    let chosen_4: f32;
    let chosen_5: f32;
    if field_45d != 0 {
        write_u32(stack + 4, chosen ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_AD70usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_AD70usize) + 4)));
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
    let global_5 = read_f32(platform::rel(0x80B2_AD5Cusize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, global_5);
    result_3
}

/// Calls the virtual method in slot `+0x264`.
///
/// # Original (untabled)
/// - Address: `0x80A0EA70` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_264_80a0ea70(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x264) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0EA80` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80166a70_80a0ea80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A0EF40` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a0f020_80a0ef40(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A0_F020usize), field_30);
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
/// - Address: `0x80A0F190` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a0f190(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A0F3F0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a0f3f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_8D80, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A0F450` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a0f450(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0FB30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0fb30() {
}

/// Calls `0x800967A0`.
///
/// # Original (untabled)
/// - Address: `0x80A0FC00` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_800967a0_80a0fc00(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_AE3Cusize));
    let method_call = platform::guest_fn!(0x8009_67A0, fn(u32, f32) -> u32);
    let result = method_call(arg3, global);
    result
}

/// Calls `0x800967A0`.
///
/// # Original (untabled)
/// - Address: `0x80A0FC10` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_800967a0_80a0fc10(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_AE3Cusize));
    let method_call = platform::guest_fn!(0x8009_67A0, fn(u32, f32) -> u32);
    let result = method_call(arg3, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A0FE20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a0fe20() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A10040` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a10040() -> u32 {
    0
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A10050` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8006a4b0_80a10050(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    let object_4 = read_u32(arg5 + 4) as usize;
    call4(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg5 as u32, arg3);
    call4(0x8019_8C30, global, 0x15F, stack as u32, 0);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let global_2 = read_f32(platform::rel(0x80B2_AE40usize));
    let method = read_u32(object_60 + 0x3FC) as usize;
    let field_10c = read_f32(object_4 + 0x10C);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(object_4 as u32, 1, 0, 0, global_2, field_10c);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A100E0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8006a4b0_80a100e0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    let object_4 = read_u32(arg5 + 4) as usize;
    call4(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg5 as u32, arg3);
    call4(0x8019_8C30, global, 0x15F, stack as u32, 0);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let global_2 = read_f32(platform::rel(0x80B2_AE40usize));
    let method = read_u32(object_60 + 0x3FC) as usize;
    let field_10c = read_f32(object_4 + 0x10C);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(object_4 as u32, 1, 0, 0, global_2, field_10c);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A101D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a101d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10870` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10870() {
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80A10C30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a16a0_80a10c30(arg3: u32) -> u32 {
    let result = call1(0x800A_16A0, arg3);
    result
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A10C40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a10c40(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A10D70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a10d70() -> u32 {
    0
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A10D80` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a10d80(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A10DB0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a10db0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A10DE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a10de0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10DF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10df0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A10E00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a10e00() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A10E10` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a10e10() -> u32 {
    1
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A10E20` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80a10e20(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A10E30` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a10e30() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A10E40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a10e40() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10E50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10e50() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A10E60` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_8016d4b0_80a10e60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x544) as u32) != 0 {
            if ((this + 0x544) as u32) != 0 {
                if ((this + 0x7F4) as u32) != 0 {
                    write_u32(this + 0x7F4, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x7F4) as u32, 0x8032_9958);
                    if ((this + 0x7F4) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x7F4) as u32, 0);
                    }
                }
                if ((this + 0x7BC) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x7BC) as u32, 0);
                }
                if ((this + 0x544) as u32) != 0 {
                    write_u32(this + 0x544, 0x8031_58D8);
                    call2(0x8008_C380, (this + 0x608) as u32, 0x8031_58D8);
                    call1(0x8008_C380, (this + 0x6AC) as u32);
                    call2(0x8008_C260, (this + 0x6AC) as u32, 0xFFFF_FFFF);
                    call2(0x8008_C260, (this + 0x608) as u32, 0xFFFF_FFFF);
                    if ((this + 0x58C) as u32) != 0 {
                        call2(0x8016_8D80, (this + 0x58C) as u32, 0);
                    }
                    call2(0x8016_9D20, (this + 0x54C) as u32, 0xFFFF_FFFF);
                }
            }
        }
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A10F80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a10f80() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10F90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10f90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10FA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10fa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A10FB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a10fb0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A10FC0` (`d_enemiesNP`), 496 bytes.
pub unsafe fn step_through_8015f7c0_80a10fc0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_5500usize));
    let global_2 = read_u32(platform::rel(0x80B3_5504usize));
    let global_3 = read_u32(platform::rel(0x80B3_5508usize));
    let global_4 = read_u32(platform::rel(0x80B3_550Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_5510usize));
    let global_6 = read_u32(platform::rel(0x80B3_5514usize));
    let global_7 = read_u32(platform::rel(0x80B3_5518usize));
    let global_8 = read_u32(platform::rel(0x80B3_551Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_5520usize));
    write_u16(platform::rel(0x80B6_EF08usize), 0x2AAB);
    write_u16(platform::rel(0x80B6_EF0Ausize), 0xD555);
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
    method_call(platform::rel(0x80B6_EF18u32), platform::rel(0x80B3_5548u32), platform::rel(0x80B3_5518u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_EF18usize), platform::rel(0x80B3_55C0u32));
    write_u32(platform::rel(0x80B6_EF24usize), local_44);
    write_u32(platform::rel(0x80B6_EF28usize), local_48);
    write_u32(platform::rel(0x80B6_EF2Cusize), local_4c);
    write_u32(platform::rel(0x80B6_EF30usize), local_38);
    write_u32(platform::rel(0x80B6_EF34usize), local_3c);
    write_u32(platform::rel(0x80B6_EF38usize), local_40);
    write_u32(platform::rel(0x80B6_EF3Cusize), local_2c);
    write_u32(platform::rel(0x80B6_EF40usize), local_30);
    write_u32(platform::rel(0x80B6_EF44usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EF18u32), platform::rel(0x80A1_11B0u32), platform::rel(0x80B6_EF0Cu32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_5524usize));
    let global_11 = read_u32(platform::rel(0x80B3_5528usize));
    let global_12 = read_u32(platform::rel(0x80B3_552Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_5530usize));
    let global_14 = read_u32(platform::rel(0x80B3_5534usize));
    let global_15 = read_u32(platform::rel(0x80B3_5538usize));
    let global_16 = read_u32(platform::rel(0x80B3_553Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_5540usize));
    let global_18 = read_u32(platform::rel(0x80B3_5544usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_1270usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B3_553Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B6_EF54u32), platform::rel(0x80B3_5568u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_EF60usize), local_20);
    write_u32(platform::rel(0x80B6_EF64usize), local_24);
    write_u32(platform::rel(0x80B6_EF68usize), local_28);
    write_u32(platform::rel(0x80B6_EF6Cusize), local_14);
    write_u32(platform::rel(0x80B6_EF70usize), local_18);
    write_u32(platform::rel(0x80B6_EF74usize), local_1c);
    write_u32(platform::rel(0x80B6_EF78usize), local_8);
    write_u32(platform::rel(0x80B6_EF7Cusize), local_c);
    write_u32(platform::rel(0x80B6_EF80usize), local_10);
    write_u32(platform::rel(0x80B6_EF54usize), platform::rel(0x80B3_558Cu32));
    write_u32(platform::rel(0x80B6_EF84usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B6_EF54u32), platform::rel(0x80A1_1210u32), platform::rel(0x80B6_EF48u32), platform::rel(0x80B3_558Cu32), local_c, local_8, local_1c, local_18);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11280` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a11360_80a11280(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_1360usize), field_30);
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
/// - Address: `0x80A114D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a114d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11640` (`d_enemiesNP`), 976 bytes.
pub unsafe fn step_through_80a122f0_80a11640(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x918, 0);
    write_u32(this + 0x99C, field_4 & 0xF);
    write_u32(this + 0x9A0, field_4 >> 28);
    write_u32(this + 0x9AC, (field_4 >> 4) & 0xF);
    write_u32(this + 0x9B0, (field_4 >> 8) & 0xF);
    write_u32(this + 0x9B4, (field_4 >> 12) & 0xF);
    write_u32(this + 0x9B8, (field_4 >> 16) & 0xF);
    if field_4 >> 28 == 0 {
        write_u32(this + 0x9A4, 0);
        call7(platform::rel(0x80A1_22F0usize), this as u32, 0, (field_4 >> 8) & 0xF, (field_4 >> 4) & 0xF, field_4 >> 28, field_4 & 0xF, field_4);
        let global = read_f32(platform::rel(0x80B2_AED8usize));
        let global_2 = read_f32(platform::rel(0x80B2_AEDCusize));
        write_u16(this + 0x500, 0);
        write_f32(this + 0x318, global);
        write_f32(this + 0x31C, global_2);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_EF98u32), global);
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_AEE0usize));
        write_f32(this + 0xB4, global_3);
        write_u32(this + 0x9A4, (field_4 >> 24) & 0xF);
        call7(platform::rel(0x80A1_1EE0usize), this as u32, (field_4 >> 12) & 0xF, (field_4 >> 8) & 0xF, (field_4 >> 4) & 0xF, field_4 >> 28, field_4 & 0xF, field_4);
        let field_9a4 = read_u32(this + 0x9A4);
        if field_9a4 == 0 {
            let global_4 = read_f32(platform::rel(0x80B2_AEE4usize));
            write_f32(this + 0xDC, global_4);
            write_f32(this + 0xE0, global_4);
            write_f32(this + 0xE4, global_4);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            call2(method, this as u32, platform::rel(0x80B6_F098u32));
        } else {
            let global_5 = read_f32(platform::rel(0x80B2_AEE8usize));
            write_f32(this + 0xDC, global_5);
            write_f32(this + 0xE0, global_5);
            write_f32(this + 0xE4, global_5);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0xD4) as usize;
            call2(method_3, this as u32, platform::rel(0x80B6_F058u32));
        }
        let global_6 = read_f32(platform::rel(0x80B2_AED8usize));
        let global_7 = read_f32(platform::rel(0x80B2_AEECusize));
        write_f32(this + 0x318, global_6);
        write_f32(this + 0x31C, global_7);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_AEB4u32), global_6);
        let global_8 = read_f32(platform::rel(0x80B2_AEF0usize));
        let global_9 = read_f32(platform::rel(0x80B2_AEF4usize));
        let global_10 = read_f32(platform::rel(0x80B2_AEF8usize));
        let global_11 = read_f32(platform::rel(0x80B2_AEE4usize));
        write_u8(this + 0x1E6, 3);
        write_f32(this + 0x188, global_8);
        write_f32(this + 0x18C, global_9);
        write_f32(this + 0x190, global_10);
        write_f32(this + 0x194, global_11);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_AEA8u32), 0, 0, global_10, global_9, global_8);
        let field_99c = read_u32(this + 0x99C);
        let chosen: f32;
        let chosen_2: f32;
        if field_99c == 0 {
            let global_12 = read_f32(platform::rel(0x80B2_AEE8usize));
            write_f32(this + 0xD0, global_12);
            let global_13 = read_f32(platform::rel(0x80B2_AEFCusize));
            write_f32(this + 0xD4, global_12);
            let global_14 = read_f32(platform::rel(0x80B2_AF00usize));
            write_f32(this + 0xD8, global_12);
            chosen = global_14;
            chosen_2 = global_13;
        } else {
            let global_15 = read_f32(platform::rel(0x80B2_AEE8usize));
            let global_16 = read_f32(platform::rel(0x80B2_AF04usize));
            write_f32(this + 0xD0, global_15);
            write_f32(this + 0xD4, global_16);
            write_f32(this + 0xD8, global_15);
            chosen = global_15;
            chosen_2 = global_15;
        }
        write_u16(this + 0x104, 0);
        let global_17 = read_f32(platform::rel(0x80B2_AEE4usize));
        write_u16(this + 0x9D4, 0);
        let global_18 = read_f32(platform::rel(0x80B2_AF08usize));
        write_u16(this + 0x9D6, 0);
        let global_19 = read_f32(platform::rel(0x80B2_AEE8usize));
        write_u16(this + 0x9D8, 0xE00);
        let global_20 = read_f32(platform::rel(0x80B2_AF00usize));
        write_u16(this + 0x9DA, 0xF200);
        let global_21 = read_f32(platform::rel(0x80B2_AF04usize));
        write_f32(stack, global_17);
        write_f32(stack + 4, global_17);
        write_f32(stack + 8, global_17);
        write_f32(stack + 0xC, global_18);
        write_f32(stack + 0x10, global_19);
        write_f32(stack + 0x14, global_20);
        write_f32(stack + 0x18, global_21);
        write_u32(stack + 0x1C, 0);
        write_u32(stack + 0x20, 0);
        write_u32(stack + 0x24, 0);
        let field_38f = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x588) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32, 0, global_20, global_19, global_18, global_17);
        let field_658 = read_u32(this + 0x658);
        write_u32(this + 0x658, field_658 | 4);
        call1(0x8007_F900, (this + 0x588) as u32);
        call2(0x8007_FD80, (this + 0x588) as u32, (this + 0x9D4) as u32);
        let global_22 = read_f32(platform::rel(0x80B2_AF0Cusize));
        let global_23 = read_f32(platform::rel(0x80B2_AEE8usize));
        let global_24 = read_f32(platform::rel(0x80B2_AF10usize));
        let global_25 = read_f32(platform::rel(0x80B2_AEF0usize));
        write_f32(stack + 0xC, global_22);
        write_f32(stack + 0x10, global_23);
        write_f32(stack + 0x14, global_24);
        write_f32(stack + 0x18, global_25);
        let field_38f_2 = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x66C) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f_2, stack as u32, global_24, global_23, global_22);
        let field_73c = read_u32(this + 0x73C);
        write_u32(this + 0x73C, field_73c | 4);
        call1(0x8007_F900, (this + 0x66C) as u32);
        call2(0x8007_FD80, (this + 0x66C) as u32, (this + 0x9D6) as u32);
        let global_26 = read_f32(platform::rel(0x80B2_AF08usize));
        let global_27 = read_f32(platform::rel(0x80B2_AF14usize));
        let global_28 = read_f32(platform::rel(0x80B2_AF00usize));
        let global_29 = read_f32(platform::rel(0x80B2_AF04usize));
        write_f32(stack + 0xC, fsubs(f64::from(global_26), f64::from(chosen_2)));
        write_f32(stack + 0x10, fadds(f64::from(global_27), f64::from(chosen)));
        write_f32(stack + 0x14, fsubs(f64::from(global_28), f64::from(chosen_2)));
        write_f32(stack + 0x18, fadds(f64::from(global_29), f64::from(chosen)));
        let field_38f_3 = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x750) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f_3, stack as u32, fsubs(f64::from(global_28), f64::from(chosen_2)), fadds(f64::from(global_27), f64::from(chosen)), fsubs(f64::from(global_26), f64::from(chosen_2)));
        let field_820 = read_u32(this + 0x820);
        write_u32(this + 0x820, field_820 | 4);
        call1(0x8007_F900, (this + 0x750) as u32);
        call2(0x8007_FD80, (this + 0x750) as u32, (this + 0x9D8) as u32);
        let global_30 = read_f32(platform::rel(0x80B2_AF08usize));
        let global_31 = read_f32(platform::rel(0x80B2_AF14usize));
        let global_32 = read_f32(platform::rel(0x80B2_AF00usize));
        let global_33 = read_f32(platform::rel(0x80B2_AF04usize));
        write_f32(stack + 0xC, fadds(f64::from(global_30), f64::from(chosen_2)));
        write_f32(stack + 0x10, fadds(f64::from(global_31), f64::from(chosen)));
        write_f32(stack + 0x14, fadds(f64::from(global_32), f64::from(chosen_2)));
        write_f32(stack + 0x18, fadds(f64::from(global_33), f64::from(chosen)));
        let field_38f_4 = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x834) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f_4, stack as u32, fadds(f64::from(global_32), f64::from(chosen_2)), fadds(f64::from(global_31), f64::from(chosen)), fadds(f64::from(global_30), f64::from(chosen_2)));
        let field_904 = read_u32(this + 0x904);
        write_u32(this + 0x904, field_904 | 4);
        call1(0x8007_F900, (this + 0x834) as u32);
        call2(0x8007_FD80, (this + 0x834) as u32, (this + 0x9DA) as u32);
    }
    1
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11AB0` (`d_enemiesNP`), 408 bytes.
pub unsafe fn step_through_80064af0_80a11ab0(this: usize) -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let field_9a0 = read_u32(this + 0x9A0);
    if field_9a0 != 0 {
        let field_9c4 = read_u32(this + 0x9C4);
        if field_9c4 == 0 {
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
            let field_998 = read_f32(this + 0x998);
            write_f32(stack + 0x14, fadds(f64::from(field_ac), f64::from(field_998)));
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
            let global = read_f32(platform::rel(0x80B2_AEE8usize));
            let global_2 = read_f32(platform::rel(0x80B2_AF04usize));
            let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
            method_call((stack + 0x50) as u32, global, global_2, global);
            call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
            let local_18 = u32::from(read_u16(stack + 0x10));
            write_u16(stack, local_18 as u16);
            call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
            let global_3 = read_f32(platform::rel(0x80B2_AEE8usize));
            let global_4 = read_f32(platform::rel(0x80B2_AEECusize));
            let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
            method_call((stack + 0x20) as u32, global_3, global_4, global_3);
            call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
            call2(0x8016_A170, (this + 0x548) as u32, (this + 0x7C) as u32);
            call2(0x8016_A150, (this + 0x548) as u32, (this + 0xDC) as u32);
            call2(0x8016_A1A0, (this + 0x548) as u32, 0);
            call3(0x8016_8180, (this + 0x548) as u32, 1, (stack + 0x80) as u32);
            let local_b4 = read_f32(stack + 0xAC);
            let local_a4 = read_f32(stack + 0x9C);
            let local_94 = read_f32(stack + 0x8C);
            write_f32(this + 0x98C, local_94);
            write_f32(this + 0x990, local_a4);
            write_f32(this + 0x994, local_b4);
            let object_548 = read_u32(this + 0x548) as usize;
            let method = read_u32(object_548 + 0x14) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
            method_call((this + 0x548) as u32, local_a4, local_b4);
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11D30` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_virtual_80a11d30(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if (object_4 as u32) != 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method_2, object_4 as u32);
        let chosen_2: u32;
        if result == 0 {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60_2 + 0x3F4) as usize;
            let result_2 = call3(method, object_4 as u32, arg3, 0);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = arg3;
    }
    chosen
}

/// Calls `0x80A11CB0`.
///
/// # Original (untabled)
/// - Address: `0x80A11DB0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80a11cb0_80a11db0(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A1_1CB0usize), arg3, arg5);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11DE0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn step_through_80654700_80a11de0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x1A2 {
        call4(platform::rel(0x8065_4700usize), object_4 as u32, arg4, arg5 as u32, object_4 as u32);
        chosen = 0;
    } else {
        let result_2 = call4(0x800A_0700, arg3, arg4, arg5 as u32, object_4 as u32);
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A11E50` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80a11e50(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    if (object_4 as u32) != 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method_2, object_4 as u32);
        if result != 0 {
            return 1;
        }
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 0);
    }
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A11ED0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a11ed0() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12400` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12410` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12410() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12510() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A125B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a125b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A125C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a125c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A125D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a125d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A125E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a125e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A125F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a125f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A126D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a126d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A126E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a126e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12750() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12760() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A128C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a128c0() {
}

/// Stores to `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x80A12BC0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_114_80a12bc0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_AF64usize));
    write_f32(this + 0x114, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A12BD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a12bd0() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A12CC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a12cc0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A12CD0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_8006cde0_80a12cd0(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: u32;
    if field_348 == field_459 {
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d5094 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_AF6Cu32))) as usize) as i16 as u32;
        chosen = ((((global >> 31).wrapping_add(global)) as i32 >> 1) as u32) as i16 as u32;
        chosen_2 = global;
        chosen_3 = 0u32.wrapping_sub(field_7f4d5094) as i16 as u32;
    } else {
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d5094_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_AF6Cu32))) as usize) as i16 as u32;
        chosen = (0u32.wrapping_sub((((global_2 >> 31).wrapping_add(global_2)) as i32 >> 1) as u32)) as i16 as u32;
        chosen_2 = global_2;
        chosen_3 = field_7f4d5094_2;
    }
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen_4: u32;
    let chosen_5: f32;
    let chosen_6: f32;
    if field_45d != 0 {
        write_u32(stack + 4, chosen ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_AF70usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_AF70usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_4 = read_f32(0x8042_C1C4);
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_3)) * f64::from(global_4)) as f32));
        let local_14 = read_u32(stack + 0xC);
        chosen_4 = local_14;
        chosen_5 = fsubs(local_8, global_3);
        chosen_6 = global_3 as f32;
    } else {
        chosen_4 = chosen;
        chosen_5 = value1;
        chosen_6 = value2;
    }
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(chosen_4) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(chosen_3) as u16);
    let method_call = platform::guest_fn!(0x8006_CDE0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_100.wrapping_add(chosen_4), chosen_4, chosen_2, chosen_3, chosen_5, chosen_6);
    call1(0x8009_55F0, this as u32);
    let global_5 = read_f32(platform::rel(0x80B2_AEE4usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, global_5);
    result_3
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A12DF0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_801676a0_80a12df0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x954), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x91C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x91C), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x588), 0x8007_F810, 0xE4, 4);
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A12EA0` (`d_enemiesNP`), 1792 bytes.
pub unsafe fn step_through_8015f7c0_80a12ea0() -> u32 {
    // The original's frame of 0x170 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 90]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_5958usize));
    let global_2 = read_u32(platform::rel(0x80B3_595Cusize));
    let global_3 = read_u32(platform::rel(0x80B3_5960usize));
    let global_4 = read_u32(platform::rel(0x80B3_5964usize));
    let global_5 = read_u32(platform::rel(0x80B3_5968usize));
    let global_6 = read_u32(platform::rel(0x80B3_596Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_5970usize));
    let global_8 = read_u32(platform::rel(0x80B3_5974usize));
    let global_9 = read_u32(platform::rel(0x80B3_5978usize));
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
    method_call(platform::rel(0x80B6_EF98u32), platform::rel(0x80B3_5A9Cu32), platform::rel(0x80B3_5970u32), global_8, global_7, global_6, global_5, global_4);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B6_EF98usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_EFA4usize), local_140);
    write_u32(platform::rel(0x80B6_EFA8usize), local_144);
    write_u32(platform::rel(0x80B6_EFACusize), local_148);
    write_u32(platform::rel(0x80B6_EFB0usize), local_134);
    write_u32(platform::rel(0x80B6_EFB4usize), local_138);
    write_u32(platform::rel(0x80B6_EFB8usize), local_13c);
    write_u32(platform::rel(0x80B6_EFBCusize), local_128);
    write_u32(platform::rel(0x80B6_EFC0usize), local_12c);
    write_u32(platform::rel(0x80B6_EFC4usize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EF98u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_EF88u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_10 = read_u32(platform::rel(0x80B3_597Cusize));
    let global_11 = read_u32(platform::rel(0x80B3_5980usize));
    let global_12 = read_u32(platform::rel(0x80B3_5984usize));
    let global_13 = read_u32(platform::rel(0x80B3_5988usize));
    let global_14 = read_u32(platform::rel(0x80B3_598Cusize));
    let global_15 = read_u32(platform::rel(0x80B3_5990usize));
    let global_16 = read_u32(platform::rel(0x80B3_5994usize));
    let global_17 = read_u32(platform::rel(0x80B3_5998usize));
    let global_18 = read_u32(platform::rel(0x80B3_599Cusize));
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
    method_call(platform::rel(0x80B6_EFD8u32), platform::rel(0x80B3_5AC0u32), platform::rel(0x80B3_5994u32), global_17, global_16, global_15, global_14, global_13);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B6_EFD8usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_EFE4usize), local_11c);
    write_u32(platform::rel(0x80B6_EFE8usize), local_120);
    write_u32(platform::rel(0x80B6_EFECusize), local_124);
    write_u32(platform::rel(0x80B6_EFF0usize), local_110);
    write_u32(platform::rel(0x80B6_EFF4usize), local_114);
    write_u32(platform::rel(0x80B6_EFF8usize), local_118);
    write_u32(platform::rel(0x80B6_EFFCusize), local_104);
    write_u32(platform::rel(0x80B6_F000usize), local_108);
    write_u32(platform::rel(0x80B6_F004usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_EFD8u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_EFC8u32), local_108, local_104, local_118, local_114, local_110);
    let global_19 = read_u32(platform::rel(0x80B3_59A0usize));
    let global_20 = read_u32(platform::rel(0x80B3_59A4usize));
    let global_21 = read_u32(platform::rel(0x80B3_59A8usize));
    let global_22 = read_u32(platform::rel(0x80B3_59ACusize));
    let global_23 = read_u32(platform::rel(0x80B3_59B0usize));
    let global_24 = read_u32(platform::rel(0x80B3_59B4usize));
    let global_25 = read_u32(platform::rel(0x80B3_59B8usize));
    let global_26 = read_u32(platform::rel(0x80B3_59BCusize));
    let global_27 = read_u32(platform::rel(0x80B3_59C0usize));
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
    method_call(platform::rel(0x80B6_F018u32), platform::rel(0x80B3_5AE8u32), platform::rel(0x80B3_59B8u32), global_26, global_25, global_24, global_23, global_22);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B6_F018usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F024usize), local_f8);
    write_u32(platform::rel(0x80B6_F028usize), local_fc);
    write_u32(platform::rel(0x80B6_F02Cusize), local_100);
    write_u32(platform::rel(0x80B6_F030usize), local_ec);
    write_u32(platform::rel(0x80B6_F034usize), local_f0);
    write_u32(platform::rel(0x80B6_F038usize), local_f4);
    write_u32(platform::rel(0x80B6_F03Cusize), local_e0);
    write_u32(platform::rel(0x80B6_F040usize), local_e4);
    write_u32(platform::rel(0x80B6_F044usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F018u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F008u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_28 = read_u32(platform::rel(0x80B3_59C4usize));
    let global_29 = read_u32(platform::rel(0x80B3_59C8usize));
    let global_30 = read_u32(platform::rel(0x80B3_59CCusize));
    let global_31 = read_u32(platform::rel(0x80B3_59D0usize));
    let global_32 = read_u32(platform::rel(0x80B3_59D4usize));
    let global_33 = read_u32(platform::rel(0x80B3_59D8usize));
    let global_34 = read_u32(platform::rel(0x80B3_59DCusize));
    let global_35 = read_u32(platform::rel(0x80B3_59E0usize));
    let global_36 = read_u32(platform::rel(0x80B3_59E4usize));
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
    method_call(platform::rel(0x80B6_F058u32), platform::rel(0x80B3_5B14u32), platform::rel(0x80B3_59DCu32), global_35, global_34, global_33, global_32, global_31);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B6_F058usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F064usize), local_d4);
    write_u32(platform::rel(0x80B6_F068usize), local_d8);
    write_u32(platform::rel(0x80B6_F06Cusize), local_dc);
    write_u32(platform::rel(0x80B6_F070usize), local_c8);
    write_u32(platform::rel(0x80B6_F074usize), local_cc);
    write_u32(platform::rel(0x80B6_F078usize), local_d0);
    write_u32(platform::rel(0x80B6_F07Cusize), local_bc);
    write_u32(platform::rel(0x80B6_F080usize), local_c0);
    write_u32(platform::rel(0x80B6_F084usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F058u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F048u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_37 = read_u32(platform::rel(0x80B3_59E8usize));
    let global_38 = read_u32(platform::rel(0x80B3_59ECusize));
    let global_39 = read_u32(platform::rel(0x80B3_59F0usize));
    let global_40 = read_u32(platform::rel(0x80B3_59F4usize));
    let global_41 = read_u32(platform::rel(0x80B3_59F8usize));
    let global_42 = read_u32(platform::rel(0x80B3_59FCusize));
    let global_43 = read_u32(platform::rel(0x80B3_5A00usize));
    let global_44 = read_u32(platform::rel(0x80B3_5A04usize));
    let global_45 = read_u32(platform::rel(0x80B3_5A08usize));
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
    method_call(platform::rel(0x80B6_F098u32), platform::rel(0x80B3_5B38u32), platform::rel(0x80B3_5A00u32), global_44, global_43, global_42, global_41, global_40);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B6_F098usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F0A4usize), local_b0);
    write_u32(platform::rel(0x80B6_F0A8usize), local_b4);
    write_u32(platform::rel(0x80B6_F0ACusize), local_b8);
    write_u32(platform::rel(0x80B6_F0B0usize), local_a4);
    write_u32(platform::rel(0x80B6_F0B4usize), local_a8);
    write_u32(platform::rel(0x80B6_F0B8usize), local_ac);
    write_u32(platform::rel(0x80B6_F0BCusize), local_98);
    write_u32(platform::rel(0x80B6_F0C0usize), local_9c);
    write_u32(platform::rel(0x80B6_F0C4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F098u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F088u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_46 = read_u32(platform::rel(0x80B3_5A0Cusize));
    let global_47 = read_u32(platform::rel(0x80B3_5A10usize));
    let global_48 = read_u32(platform::rel(0x80B3_5A14usize));
    let global_49 = read_u32(platform::rel(0x80B3_5A18usize));
    let global_50 = read_u32(platform::rel(0x80B3_5A1Cusize));
    let global_51 = read_u32(platform::rel(0x80B3_5A20usize));
    let global_52 = read_u32(platform::rel(0x80B3_5A24usize));
    let global_53 = read_u32(platform::rel(0x80B3_5A28usize));
    let global_54 = read_u32(platform::rel(0x80B3_5A2Cusize));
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
    method_call(platform::rel(0x80B6_F0D8u32), platform::rel(0x80B3_5B5Cu32), platform::rel(0x80B3_5A24u32), global_53, global_52, global_51, global_50, global_49);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B6_F0D8usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F0E4usize), local_8c);
    write_u32(platform::rel(0x80B6_F0E8usize), local_90);
    write_u32(platform::rel(0x80B6_F0ECusize), local_94);
    write_u32(platform::rel(0x80B6_F0F0usize), local_80);
    write_u32(platform::rel(0x80B6_F0F4usize), local_84);
    write_u32(platform::rel(0x80B6_F0F8usize), local_88);
    write_u32(platform::rel(0x80B6_F0FCusize), local_74);
    write_u32(platform::rel(0x80B6_F100usize), local_78);
    write_u32(platform::rel(0x80B6_F104usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F0D8u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F0C8u32), local_78, local_74, local_88, local_84, local_80);
    let global_55 = read_u32(platform::rel(0x80B3_5A30usize));
    let global_56 = read_u32(platform::rel(0x80B3_5A34usize));
    let global_57 = read_u32(platform::rel(0x80B3_5A38usize));
    let global_58 = read_u32(platform::rel(0x80B3_5A3Cusize));
    let global_59 = read_u32(platform::rel(0x80B3_5A40usize));
    let global_60 = read_u32(platform::rel(0x80B3_5A44usize));
    let global_61 = read_u32(platform::rel(0x80B3_5A48usize));
    let global_62 = read_u32(platform::rel(0x80B3_5A4Cusize));
    let global_63 = read_u32(platform::rel(0x80B3_5A50usize));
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
    method_call(platform::rel(0x80B6_F118u32), platform::rel(0x80B3_5B80u32), platform::rel(0x80B3_5A48u32), global_62, global_61, global_60, global_59, global_58);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_F118usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F124usize), local_68);
    write_u32(platform::rel(0x80B6_F128usize), local_6c);
    write_u32(platform::rel(0x80B6_F12Cusize), local_70);
    write_u32(platform::rel(0x80B6_F130usize), local_5c);
    write_u32(platform::rel(0x80B6_F134usize), local_60);
    write_u32(platform::rel(0x80B6_F138usize), local_64);
    write_u32(platform::rel(0x80B6_F13Cusize), local_50);
    write_u32(platform::rel(0x80B6_F140usize), local_54);
    write_u32(platform::rel(0x80B6_F144usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F118u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F108u32), local_54, local_50, local_64, local_60, local_5c);
    let global_64 = read_u32(platform::rel(0x80B3_5A54usize));
    let global_65 = read_u32(platform::rel(0x80B3_5A58usize));
    let global_66 = read_u32(platform::rel(0x80B3_5A5Cusize));
    let global_67 = read_u32(platform::rel(0x80B3_5A60usize));
    let global_68 = read_u32(platform::rel(0x80B3_5A64usize));
    let global_69 = read_u32(platform::rel(0x80B3_5A68usize));
    let global_70 = read_u32(platform::rel(0x80B3_5A6Cusize));
    let global_71 = read_u32(platform::rel(0x80B3_5A70usize));
    let global_72 = read_u32(platform::rel(0x80B3_5A74usize));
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
    method_call(platform::rel(0x80B6_F158u32), platform::rel(0x80B3_5BA4u32), platform::rel(0x80B3_5A6Cu32), global_71, global_70, global_69, global_68, global_67);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F158usize), platform::rel(0x80B3_5C24u32));
    write_u32(platform::rel(0x80B6_F164usize), local_44);
    write_u32(platform::rel(0x80B6_F168usize), local_48);
    write_u32(platform::rel(0x80B6_F16Cusize), local_4c);
    write_u32(platform::rel(0x80B6_F170usize), local_38);
    write_u32(platform::rel(0x80B6_F174usize), local_3c);
    write_u32(platform::rel(0x80B6_F178usize), local_40);
    write_u32(platform::rel(0x80B6_F17Cusize), local_2c);
    write_u32(platform::rel(0x80B6_F180usize), local_30);
    write_u32(platform::rel(0x80B6_F184usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F158u32), platform::rel(0x80A1_35A0u32), platform::rel(0x80B6_F148u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_73 = read_u32(platform::rel(0x80B3_5A78usize));
    let global_74 = read_u32(platform::rel(0x80B3_5A7Cusize));
    let global_75 = read_u32(platform::rel(0x80B3_5A80usize));
    let global_76 = read_u32(platform::rel(0x80B3_5A84usize));
    let global_77 = read_u32(platform::rel(0x80B3_5A88usize));
    let global_78 = read_u32(platform::rel(0x80B3_5A8Cusize));
    let global_79 = read_u32(platform::rel(0x80B3_5A90usize));
    let global_80 = read_u32(platform::rel(0x80B3_5A94usize));
    let global_81 = read_u32(platform::rel(0x80B3_5A98usize));
    write_u32(stack, global_73);
    write_u32(stack + 4, global_74);
    write_u32(stack + 8, global_75);
    write_u32(stack + 0xC, global_76);
    write_u32(stack + 0x10, global_77);
    write_u32(stack + 0x14, global_78);
    write_u32(stack + 0x18, global_79);
    write_u32(stack + 0x1C, global_80);
    write_u32(stack + 0x20, global_81);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_3660usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_17 = method_call(platform::rel(0x80B3_5A90u32), global_80, global_79, global_78, global_77, global_76, global_75, global_74);
    call2(0x8015_F7C0, platform::rel(0x80B6_F194u32), platform::rel(0x80B3_5BCCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F1A0usize), local_20);
    write_u32(platform::rel(0x80B6_F1A4usize), local_24);
    write_u32(platform::rel(0x80B6_F1A8usize), local_28);
    write_u32(platform::rel(0x80B6_F1ACusize), local_14);
    write_u32(platform::rel(0x80B6_F1B0usize), local_18);
    write_u32(platform::rel(0x80B6_F1B4usize), local_1c);
    write_u32(platform::rel(0x80B6_F1B8usize), local_8);
    write_u32(platform::rel(0x80B6_F1BCusize), local_c);
    write_u32(platform::rel(0x80B6_F1C0usize), local_10);
    write_u32(platform::rel(0x80B6_F194usize), platform::rel(0x80B3_5BF0u32));
    write_u32(platform::rel(0x80B6_F1C4usize), result_17);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_19 = method_call(platform::rel(0x80B6_F194u32), platform::rel(0x80A1_3600u32), platform::rel(0x80B6_F188u32), platform::rel(0x80B3_5BF0u32), local_c, local_8, local_1c, local_18);
    result_19
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A13670` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a13750_80a13670(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_3750usize), field_30);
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
/// - Address: `0x80A138C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a138c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A13A00` (`d_enemiesNP`), 568 bytes.
pub unsafe fn step_through_8006d090_80a13a00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B020usize));
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B058usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B058usize) + 4)));
    write_u32(stack + 4, (field_4 >> 4) & 0xF);
    let global_3 = read_f32(platform::rel(0x80B2_B024usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u8(this + 0x348, (field_4 & 0xF) as u8);
    write_u32(this + 0x788, field_4 & 0xF);
    write_f32(this + 0x790, (f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32);
    if field_4 & 0xF != 0 {
        write_f32(this + 0x790, -((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32));
    }
    let global_4 = read_f32(platform::rel(0x80B2_B028usize));
    let field_790 = read_f32(this + 0x790);
    let global_5 = read_f32(platform::rel(0x80B2_B02Cusize));
    let global_6 = read_f32(platform::rel(0x80B2_B030usize));
    write_f32(this + 0xE8, field_790);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_4);
    write_f32(this + 0xF4, global_4);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global_4);
    write_f32(this + 0x114, global_6);
    write_u8(this + 0x36D, 0);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_B000u32), 0, platform::rel(0x80B2_B010u32), global_5, global_4, field_790);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    call2(platform::rel(0x80A1_3E60usize), this as u32, 0x8042_C1A4);
    let global_7 = read_f32(platform::rel(0x80B2_B034usize));
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x606, global_8 as u8);
    let global_9 = read_f32(platform::rel(0x80B2_B038usize));
    write_u8(this + 0x601, 3);
    let global_10 = read_f32(platform::rel(0x80B2_B03Cusize));
    let global_11 = read_f32(platform::rel(0x80B2_B040usize));
    let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x6D0) as u32, this as u32, global_7, global_9, global_10, global_11);
    let global_12 = read_f32(platform::rel(0x80B2_B044usize));
    let global_13 = read_f32(platform::rel(0x80B2_B040usize));
    let global_14 = read_f32(platform::rel(0x80B2_B048usize));
    let global_15 = read_f32(platform::rel(0x80B2_B038usize));
    let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x72C) as u32, this as u32, global_12, global_13, global_14, global_15);
    let global_16 = read_f32(platform::rel(0x80B2_B050usize));
    let global_17 = read_f32(platform::rel(0x80B2_B04Cusize));
    let global_18 = read_f32(platform::rel(0x80B2_B054usize));
    let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5BC) as u32, this as u32, global_17, global_16, global_18, global_16);
    let global_19 = read_f32(platform::rel(0x80B2_B03Cusize));
    let global_20 = read_f32(platform::rel(0x80B2_B040usize));
    let global_21 = read_f32(platform::rel(0x80B2_B04Cusize));
    let global_22 = read_f32(platform::rel(0x80B2_B050usize));
    let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x618) as u32, this as u32, global_19, global_20, global_21, global_22);
    let global_23 = read_f32(platform::rel(0x80B2_B054usize));
    let global_24 = read_f32(platform::rel(0x80B2_B050usize));
    let global_25 = read_f32(platform::rel(0x80B2_B044usize));
    let global_26 = read_f32(platform::rel(0x80B2_B040usize));
    let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x674) as u32, this as u32, global_23, global_24, global_25, global_26);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_AFD8u32));
    let global_27 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x71A, global_27 as u8);
    write_u8(this + 0x715, 3);
    let global_28 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x776, global_28 as u8);
    write_u8(this + 0x771, 3);
    let global_29 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x662, global_29 as u8);
    write_u8(this + 0x65D, 3);
    let global_30 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x6BE, global_30 as u8);
    write_u8(this + 0x6B9, 3);
    call1(0x800D_AE80, (this + 0x72C) as u32);
    call1(0x800D_AE80, (this + 0x6D0) as u32);
    call1(0x800D_AE80, (this + 0x5BC) as u32);
    call1(0x800D_AE80, (this + 0x674) as u32);
    call1(0x800D_AE80, (this + 0x618) as u32);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B6_F1D8u32));
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A13C40` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_80064f50_80a13c40(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_3 = read_u32(object_5bc + 0xC) as usize;
    call1(method_3, (this + 0x5BC) as u32);
    let object_6d0 = read_u32(this + 0x6D0) as usize;
    let method_2 = read_u32(object_6d0 + 0xC) as usize;
    call1(method_2, (this + 0x6D0) as u32);
    let object_72c = read_u32(this + 0x72C) as usize;
    let method_4 = read_u32(object_72c + 0xC) as usize;
    call1(method_4, (this + 0x72C) as u32);
    let object_618 = read_u32(this + 0x618) as usize;
    let method_6 = read_u32(object_618 + 0xC) as usize;
    call1(method_6, (this + 0x618) as u32);
    let object_674 = read_u32(this + 0x674) as usize;
    let method_5 = read_u32(object_674 + 0xC) as usize;
    call1(method_5, (this + 0x674) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A13E00` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_800daed0_80a13e00(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x5BC));
    call1(0x800D_AED0, arg3.wrapping_add(0x6D0));
    call1(0x800D_AED0, arg3.wrapping_add(0x72C));
    call1(0x800D_AED0, arg3.wrapping_add(0x618));
    call1(0x800D_AED0, arg3.wrapping_add(0x674));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A13F90` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_virtual_80a13f90(this: usize, arg4: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B6_F1D8u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_5c = read_f32(arg4 + 0x5C);
        let chosen_2: u32;
        if field_348 == 1 {
            let global = read_f32(platform::rel(0x80B2_B028usize));
            if field_5c > global {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
                let result_3 = method_call(this as u32, platform::rel(0x80B6_F218u32), field_5c);
                return result_3;
            }
            chosen_2 = platform::rel(0x80B3_0000u32);
        } else {
            chosen_2 = result_2;
        }
        let chosen_3: u32;
        if field_348 == 0 {
            let global_2 = read_f32(platform::rel(0x80B2_B028usize));
            let chosen_4: u32;
            if field_5c < global_2 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_2 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
                let result_4 = method_call(this as u32, platform::rel(0x80B6_F218u32), field_5c);
                chosen_4 = result_4;
            } else {
                chosen_4 = platform::rel(0x80B3_0000u32);
            }
            chosen_3 = chosen_4;
        } else {
            chosen_3 = chosen_2;
        }
        chosen = chosen_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Stores 2 fields, starting at `+0xF8`.
///
/// # Original (untabled)
/// - Address: `0x80A14060` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_f8_80a14060(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B028usize));
    write_f32(this + 0xF8, global);
    write_f32(this + 0x114, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A14080` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a14080() {
}

/// Stores 2 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80A14110` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_348_80a14110(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_B028usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A14130` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a14130() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14210` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14210() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14220` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14220() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14230` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14230() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A14240` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a14240() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14250` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14250() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14260` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14260() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14270` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14270() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14280` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14280() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14290` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a14290() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A142A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a142a0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A142B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a142b0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A142C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a142c0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A142D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a142d0() -> u32 {
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A142E0` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_800dae00_80a142e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x72C) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x72C), 0);
        }
        if arg3.wrapping_add(0x6D0) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x6D0), 0);
        }
        if arg3.wrapping_add(0x674) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x674), 0);
        }
        if arg3.wrapping_add(0x618) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x618), 0);
        }
        if arg3.wrapping_add(0x5BC) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x5BC), 0);
        }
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
/// - Address: `0x80A143C0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a143c0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_5F18usize));
    let global_2 = read_u32(platform::rel(0x80B3_5F1Cusize));
    let global_3 = read_u32(platform::rel(0x80B3_5F20usize));
    let global_4 = read_u32(platform::rel(0x80B3_5F24usize));
    let global_5 = read_u32(platform::rel(0x80B3_5F28usize));
    let global_6 = read_u32(platform::rel(0x80B3_5F2Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_5F30usize));
    let global_8 = read_u32(platform::rel(0x80B3_5F34usize));
    let global_9 = read_u32(platform::rel(0x80B3_5F38usize));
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
    method_call(platform::rel(0x80B6_F1D8u32), platform::rel(0x80B3_5F60u32), platform::rel(0x80B3_5F30u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F1D8usize), platform::rel(0x80B3_5F98u32));
    write_u32(platform::rel(0x80B6_F1E4usize), local_44);
    write_u32(platform::rel(0x80B6_F1E8usize), local_48);
    write_u32(platform::rel(0x80B6_F1ECusize), local_4c);
    write_u32(platform::rel(0x80B6_F1F0usize), local_38);
    write_u32(platform::rel(0x80B6_F1F4usize), local_3c);
    write_u32(platform::rel(0x80B6_F1F8usize), local_40);
    write_u32(platform::rel(0x80B6_F1FCusize), local_2c);
    write_u32(platform::rel(0x80B6_F200usize), local_30);
    write_u32(platform::rel(0x80B6_F204usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F1D8u32), platform::rel(0x80A1_4580u32), platform::rel(0x80B6_F1C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_5F3Cusize));
    let global_11 = read_u32(platform::rel(0x80B3_5F40usize));
    let global_12 = read_u32(platform::rel(0x80B3_5F44usize));
    let global_13 = read_u32(platform::rel(0x80B3_5F48usize));
    let global_14 = read_u32(platform::rel(0x80B3_5F4Cusize));
    let global_15 = read_u32(platform::rel(0x80B3_5F50usize));
    let global_16 = read_u32(platform::rel(0x80B3_5F54usize));
    let global_17 = read_u32(platform::rel(0x80B3_5F58usize));
    let global_18 = read_u32(platform::rel(0x80B3_5F5Cusize));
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
    method_call(platform::rel(0x80B6_F218u32), platform::rel(0x80B3_5F7Cu32), platform::rel(0x80B3_5F54u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F218usize), platform::rel(0x80B3_5F98u32));
    write_u32(platform::rel(0x80B6_F224usize), local_20);
    write_u32(platform::rel(0x80B6_F228usize), local_24);
    write_u32(platform::rel(0x80B6_F22Cusize), local_28);
    write_u32(platform::rel(0x80B6_F230usize), local_14);
    write_u32(platform::rel(0x80B6_F234usize), local_18);
    write_u32(platform::rel(0x80B6_F238usize), local_1c);
    write_u32(platform::rel(0x80B6_F23Cusize), global_10);
    write_u32(platform::rel(0x80B6_F240usize), local_c);
    write_u32(platform::rel(0x80B6_F244usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_F218u32), platform::rel(0x80A1_4580u32), platform::rel(0x80B6_F208u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A145E0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a145e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A14670` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a14670(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A14C40` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80064f50_80a14c40(this: usize) -> u32 {
    write_u32(this + 0x568, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A14CC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a14cc0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A14CD0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn return_1_80a14cd0() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A14CE0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80a14ce0(this: usize) -> u32 {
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
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 != 0 {
        let global = read_f32(platform::rel(0x80B2_B0F8usize));
        write_f32(stack + 0x1C, global);
    }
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
    let result_8 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_8
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A14E30` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_e8_80a14e30(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_B100usize));
    let global_2 = read_f32(platform::rel(0x80B2_B0ECusize));
    let field_0 = read_f32(((field_348 << 2).wrapping_add((field_4.rotate_left(3) & 0x18).wrapping_add(platform::rel(0x80B2_B0C0u32)))) as usize);
    write_f32(this + 0xE8, field_0);
    write_f32(this + 0xF4, field_0);
    write_f32(this + 0xF8, global);
    write_f32(this + 0xFC, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A14E70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a14e70() {
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80A150C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a16a0_80a150c0(arg3: u32) -> u32 {
    let result = call1(0x800A_16A0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A150D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a150d0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A150E0` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_8006cde0_80a150e0(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d4ef4 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_B10Cu32))) as usize) as i16 as u32;
        chosen = global;
        chosen_2 = 0u32.wrapping_sub(field_7f4d4ef4) as i16 as u32;
    } else {
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d4ef4_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_B10Cu32))) as usize) as i16 as u32;
        chosen = 0u32.wrapping_sub(global_2) as i16 as u32;
        chosen_2 = field_7f4d4ef4_2;
    }
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen_3: u32;
    let chosen_4: f32;
    let chosen_5: f32;
    if field_45d != 0 {
        write_u32(stack + 4, chosen ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B118usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B118usize) + 4)));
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
    let global_5 = read_f32(platform::rel(0x80B2_B110usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, global_5);
    result_3
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A15550` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a15550(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A15580` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a15580(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A155B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a155b0() -> u32 {
    0
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A155C0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8016d4b0_80a155c0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x65C) as u32) != 0 {
            if ((this + 0x65C) as u32) != 0 {
                write_u32(this + 0x65C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x65C) as u32, 0x8032_9958);
                if ((this + 0x65C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x65C) as u32, 0);
                }
            }
        }
        call2(0x8006_CFA0, (this + 0x56C) as u32, 0xFFFF_FFFF);
        call2(0x8016_A340, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A15680` (`d_enemiesNP`), 492 bytes.
pub unsafe fn step_through_8015f7c0_80a15680() -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_62C0usize));
    let global_2 = read_u32(platform::rel(0x80B3_62C4usize));
    let global_3 = read_u32(platform::rel(0x80B3_62C8usize));
    let global_4 = read_u32(platform::rel(0x80B3_62CCusize));
    let global_5 = read_u32(platform::rel(0x80B3_62D0usize));
    let global_6 = read_u32(platform::rel(0x80B3_62D4usize));
    let global_7 = read_u32(platform::rel(0x80B3_62D8usize));
    let global_8 = read_u32(platform::rel(0x80B3_62DCusize));
    let global_9 = read_u32(platform::rel(0x80B3_62E0usize));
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
    method_call(platform::rel(0x80B6_F258u32), platform::rel(0x80B3_6308u32), platform::rel(0x80B3_62D8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F258usize), platform::rel(0x80B3_6388u32));
    write_u32(platform::rel(0x80B6_F264usize), local_44);
    write_u32(platform::rel(0x80B6_F268usize), local_48);
    write_u32(platform::rel(0x80B6_F26Cusize), local_4c);
    write_u32(platform::rel(0x80B6_F270usize), local_38);
    write_u32(platform::rel(0x80B6_F274usize), local_3c);
    write_u32(platform::rel(0x80B6_F278usize), local_40);
    write_u32(platform::rel(0x80B6_F27Cusize), local_2c);
    write_u32(platform::rel(0x80B6_F280usize), local_30);
    write_u32(platform::rel(0x80B6_F284usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F258u32), platform::rel(0x80A1_5870u32), platform::rel(0x80B6_F248u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_62E4usize));
    let global_11 = read_u32(platform::rel(0x80B3_62E8usize));
    let global_12 = read_u32(platform::rel(0x80B3_62ECusize));
    let global_13 = read_u32(platform::rel(0x80B3_62F0usize));
    let global_14 = read_u32(platform::rel(0x80B3_62F4usize));
    let global_15 = read_u32(platform::rel(0x80B3_62F8usize));
    let global_16 = read_u32(platform::rel(0x80B3_62FCusize));
    let global_17 = read_u32(platform::rel(0x80B3_6300usize));
    let global_18 = read_u32(platform::rel(0x80B3_6304usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_5930usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B3_62FCu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B6_F294u32), platform::rel(0x80B3_632Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F2A0usize), local_20);
    write_u32(platform::rel(0x80B6_F2A4usize), local_24);
    write_u32(platform::rel(0x80B6_F2A8usize), local_28);
    write_u32(platform::rel(0x80B6_F2ACusize), local_14);
    write_u32(platform::rel(0x80B6_F2B0usize), local_18);
    write_u32(platform::rel(0x80B6_F2B4usize), local_1c);
    write_u32(platform::rel(0x80B6_F2B8usize), local_8);
    write_u32(platform::rel(0x80B6_F2BCusize), local_c);
    write_u32(platform::rel(0x80B6_F2C0usize), local_10);
    write_u32(platform::rel(0x80B6_F294usize), platform::rel(0x80B3_6354u32));
    write_u32(platform::rel(0x80B6_F2C4usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B6_F294u32), platform::rel(0x80A1_58D0u32), platform::rel(0x80B6_F288u32), platform::rel(0x80B3_6354u32), local_c, local_8, local_1c, local_18);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A15940` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a15a20_80a15940(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_5A20usize), field_30);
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
/// - Address: `0x80A15B90` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a15b90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A15E80` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_8007fda0_80a15e80(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_810 = read_u32(this + 0x810);
    if field_810 != 0 {
        call1(0x8007_FDA0, (this + 0x534) as u32);
    }
    call1(0x8002_17B0, this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A15EF0` (`d_enemiesNP`), 408 bytes.
pub unsafe fn step_through_80064af0_80a15ef0(this: usize) -> u32 {
    // The original's frame of 0xd0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 50]);
    let stack = locals.as_mut_ptr() as usize;
    let field_810 = read_u32(this + 0x810);
    if field_810 != 0 {
        let field_817 = u32::from(read_u8(this + 0x817));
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
        let global = read_f32(platform::rel(0x80B2_B170usize));
        let local_20 = read_f32(stack + 0x18);
        let local_24 = read_f32(stack + 0x1C);
        let local_1c = read_f32(stack + 0x14);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, local_1c, fadds(f64::from(global), f64::from(local_20)), local_24);
        let field_dc = read_f32(this + 0xDC);
        let field_e0 = read_f32(this + 0xE0);
        let field_e4 = read_f32(this + 0xE4);
        let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x80) as u32, field_dc, field_e0, field_e4);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x80) as u32, (this + 0x7C) as u32);
        let local_16 = u32::from(read_u16(stack + 0xE));
        write_u16(stack + 8, local_16 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
        let global_2 = read_f32(platform::rel(0x80B2_B168usize));
        let global_3 = read_f32(platform::rel(0x80B2_B170usize));
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x50) as u32, global_2, global_3, global_2);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
        let local_14 = u32::from(read_u16(stack + 0xC));
        write_u16(stack + 4, local_14 as u16);
        call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
        let global_4 = read_f32(platform::rel(0x80B2_B168usize));
        let global_5 = read_f32(platform::rel(0x80B2_B174usize));
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((stack + 0x20) as u32, global_4, global_5, global_4);
        call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
        let local_18 = u32::from(read_u16(stack + 0x10));
        write_u16(stack, local_18 as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, ((this as u32).wrapping_add(field_817.rotate_left(6) & 0x3FC0)).wrapping_add(0x6B8), (this + 0x7C) as u32);
        call2(0x8016_A1A0, ((this as u32).wrapping_add(field_817.rotate_left(6) & 0x3FC0)).wrapping_add(0x6B8), 0);
        let object_6b8 = read_u32((((this as u32).wrapping_add(field_817.rotate_left(6) & 0x3FC0)).wrapping_add(0x6B8)) as usize) as usize;
        let method = read_u32(object_6b8 + 0x14) as usize;
        call1(method, ((this as u32).wrapping_add(field_817.rotate_left(6) & 0x3FC0)).wrapping_add(0x6B8));
    }
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A16090` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_8007f950_80a16090(this: usize) -> u32 {
    let field_810 = read_u32(this + 0x810);
    if field_810 != 0 {
        call1(0x8007_F950, (this + 0x534) as u32);
    }
    1
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A16540` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a16540(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B1F8usize));
    write_f32(this + 0xEC, global);
}

/// Calls `0x80022E90`.
///
/// # Original (untabled)
/// - Address: `0x80A16550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80022e90_80a16550(arg3: u32) -> u32 {
    let result = call1(0x8002_2E90, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A16560` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80022dc0_80a16560(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_B1FCusize));
    let field_ec = read_f32(this + 0xEC);
    let global_2 = read_f32(platform::rel(0x80B2_B200usize));
    write_f32(this + 0xEC, fsubs(f64::from(field_ec), f64::from(global)));
    if fsubs(f64::from(field_ec), f64::from(global)) <= global_2 {
        let global_3 = read_f32(platform::rel(0x80B2_B1F8usize));
        write_f32(this + 0xEC, global_3);
    }
    let method_call = platform::guest_fn!(0x8002_2DC0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, 0, fsubs(f64::from(field_ec), f64::from(global)), field_ec);
    let result_2 = call1(0x8006_CD40, this as u32);
    let field_630 = read_f32(this + 0x630);
    let field_b0 = read_f32(this + 0xB0);
    let chosen: u32;
    if field_630 >= field_b0 {
        let field_816 = u32::from(read_u8(this + 0x816));
        let global_4 = read_f32(platform::rel(0x80B2_B164usize));
        write_f32(this + 0xB0, field_630);
        write_f32(this + 0xDC, global_4);
        write_f32(this + 0xE0, global_4);
        write_f32(this + 0xE4, global_4);
        write_u8(this + 0x675, 0);
        write_u8(this + 0x676, 0);
        write_u8(this + 0x677, 0);
        write_u8(this + 0x678, 0);
        write_u8(this + 0x817, field_816 as u8);
        write_u8(this + 0x816, field_816.wrapping_sub(1) as u8);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, platform::rel(0x80B6_F2D8u32), field_816, 0, field_630);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A16640` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a16640(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B200usize));
    write_f32(this + 0xEC, global);
}

/// Calls `0x80022F70`.
///
/// # Original (untabled)
/// - Address: `0x80A16650` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80022f70_80a16650(arg3: u32) -> u32 {
    let result = call1(0x8002_2F70, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A16660` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_80022dc0_80a16660(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_B1FCusize));
    let field_ec = read_f32(this + 0xEC);
    let global_2 = read_f32(platform::rel(0x80B2_B1F8usize));
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(global)));
    if fadds(f64::from(field_ec), f64::from(global)) >= global_2 {
        write_f32(this + 0xEC, global_2);
    }
    let method_call = platform::guest_fn!(0x8002_2DC0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, 1, fadds(f64::from(field_ec), f64::from(global)), field_ec);
    let result_2 = call1(0x8006_CD40, this as u32);
    let field_630 = read_f32(this + 0x630);
    let field_b0 = read_f32(this + 0xB0);
    let chosen: u32;
    if field_630 <= field_b0 {
        let field_816 = u32::from(read_u8(this + 0x816));
        let global_3 = read_f32(platform::rel(0x80B2_B164usize));
        write_f32(this + 0xB0, field_630);
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
        write_u8(this + 0x675, 0);
        write_u8(this + 0x676, 0);
        write_u8(this + 0x677, 0);
        write_u8(this + 0x678, 0);
        write_u8(this + 0x817, field_816 as u8);
        write_u8(this + 0x816, field_816.wrapping_sub(1) as u8);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, platform::rel(0x80B6_F2D8u32), field_816, 0, field_630);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16740` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16740() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16750() {
}

/// Writes fixed values, starting at `+0x810`.
///
/// # Original (untabled)
/// - Address: `0x80A16800` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_810_80a16800(this: usize) {
    write_u32(this + 0x810, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16810` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A168D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a168d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A168E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a168e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A168F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a168f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16910() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16920` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16920() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16930` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16930() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A16940` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a16940() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A16950` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_802dca98_80a16950(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x6B8), 0x8016_9D20, 0x40, 5);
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

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A169F0` (`d_enemiesNP`), 928 bytes.
pub unsafe fn step_through_8015f7c0_80a169f0() -> u32 {
    // The original's frame of 0xd0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 50]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_6764usize));
    let global_2 = read_u32(platform::rel(0x80B3_6768usize));
    let global_3 = read_u32(platform::rel(0x80B3_676Cusize));
    let global_4 = read_u32(platform::rel(0x80B3_6770usize));
    let global_5 = read_u32(platform::rel(0x80B3_6774usize));
    let global_6 = read_u32(platform::rel(0x80B3_6778usize));
    let global_7 = read_u32(platform::rel(0x80B3_677Cusize));
    let global_8 = read_u32(platform::rel(0x80B3_6780usize));
    let global_9 = read_u32(platform::rel(0x80B3_6784usize));
    write_u32(stack + 0x7C, global);
    write_u32(stack + 0x80, global_2);
    write_u32(stack + 0x84, global_3);
    write_u32(stack + 0x88, global_4);
    write_u32(stack + 0x8C, global_5);
    write_u32(stack + 0x90, global_6);
    write_u32(stack + 0x94, global_7);
    write_u32(stack + 0x98, global_8);
    write_u32(stack + 0x9C, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F2D8u32), platform::rel(0x80B3_67F4u32), platform::rel(0x80B3_677Cu32), global_8, global_7, global_6, global_5, global_4);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    write_u32(platform::rel(0x80B6_F2D8usize), platform::rel(0x80B3_68B0u32));
    write_u32(platform::rel(0x80B6_F2E4usize), local_9c);
    write_u32(platform::rel(0x80B6_F2E8usize), local_a0);
    write_u32(platform::rel(0x80B6_F2ECusize), local_a4);
    write_u32(platform::rel(0x80B6_F2F0usize), local_90);
    write_u32(platform::rel(0x80B6_F2F4usize), local_94);
    write_u32(platform::rel(0x80B6_F2F8usize), local_98);
    write_u32(platform::rel(0x80B6_F2FCusize), local_84);
    write_u32(platform::rel(0x80B6_F300usize), local_88);
    write_u32(platform::rel(0x80B6_F304usize), local_8c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F2D8u32), platform::rel(0x80A1_6D90u32), platform::rel(0x80B6_F2C8u32), local_88, local_84, local_98, local_94, local_90);
    let global_10 = read_u32(platform::rel(0x80B3_6788usize));
    let global_11 = read_u32(platform::rel(0x80B3_678Cusize));
    let global_12 = read_u32(platform::rel(0x80B3_6790usize));
    let global_13 = read_u32(platform::rel(0x80B3_6794usize));
    let global_14 = read_u32(platform::rel(0x80B3_6798usize));
    let global_15 = read_u32(platform::rel(0x80B3_679Cusize));
    let global_16 = read_u32(platform::rel(0x80B3_67A0usize));
    let global_17 = read_u32(platform::rel(0x80B3_67A4usize));
    let global_18 = read_u32(platform::rel(0x80B3_67A8usize));
    write_u32(stack + 0x58, global_10);
    write_u32(stack + 0x5C, global_11);
    write_u32(stack + 0x60, global_12);
    write_u32(stack + 0x64, global_13);
    write_u32(stack + 0x68, global_14);
    write_u32(stack + 0x6C, global_15);
    write_u32(stack + 0x70, global_16);
    write_u32(stack + 0x74, global_17);
    write_u32(stack + 0x78, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F318u32), platform::rel(0x80B3_6818u32), platform::rel(0x80B3_67A0u32), global_17, global_16, global_15, global_14, global_13);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    write_u32(platform::rel(0x80B6_F318usize), platform::rel(0x80B3_68B0u32));
    write_u32(platform::rel(0x80B6_F324usize), local_78);
    write_u32(platform::rel(0x80B6_F328usize), local_7c);
    write_u32(platform::rel(0x80B6_F32Cusize), local_80);
    write_u32(platform::rel(0x80B6_F330usize), local_6c);
    write_u32(platform::rel(0x80B6_F334usize), local_70);
    write_u32(platform::rel(0x80B6_F338usize), local_74);
    write_u32(platform::rel(0x80B6_F33Cusize), local_60);
    write_u32(platform::rel(0x80B6_F340usize), local_64);
    write_u32(platform::rel(0x80B6_F344usize), local_68);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F318u32), platform::rel(0x80A1_6D90u32), platform::rel(0x80B6_F308u32), local_64, local_60, local_74, local_70, local_6c);
    let global_19 = read_u32(platform::rel(0x80B3_67ACusize));
    let global_20 = read_u32(platform::rel(0x80B3_67B0usize));
    let global_21 = read_u32(platform::rel(0x80B3_67B4usize));
    let global_22 = read_u32(platform::rel(0x80B3_67B8usize));
    let global_23 = read_u32(platform::rel(0x80B3_67BCusize));
    let global_24 = read_u32(platform::rel(0x80B3_67C0usize));
    let global_25 = read_u32(platform::rel(0x80B3_67C4usize));
    let global_26 = read_u32(platform::rel(0x80B3_67C8usize));
    let global_27 = read_u32(platform::rel(0x80B3_67CCusize));
    write_u32(stack + 0x34, global_19);
    write_u32(stack + 0x38, global_20);
    write_u32(stack + 0x3C, global_21);
    write_u32(stack + 0x40, global_22);
    write_u32(stack + 0x44, global_23);
    write_u32(stack + 0x48, global_24);
    write_u32(stack + 0x4C, global_25);
    write_u32(stack + 0x50, global_26);
    write_u32(stack + 0x54, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_6E60usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B3_67C4u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B6_F354u32), platform::rel(0x80B3_6838u32));
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    write_u32(platform::rel(0x80B6_F360usize), local_54);
    write_u32(platform::rel(0x80B6_F364usize), local_58);
    write_u32(platform::rel(0x80B6_F368usize), local_5c);
    write_u32(platform::rel(0x80B6_F36Cusize), local_48);
    write_u32(platform::rel(0x80B6_F370usize), local_4c);
    write_u32(platform::rel(0x80B6_F374usize), local_50);
    write_u32(platform::rel(0x80B6_F378usize), local_3c);
    write_u32(platform::rel(0x80B6_F37Cusize), local_40);
    write_u32(platform::rel(0x80B6_F380usize), local_44);
    write_u32(platform::rel(0x80B6_F354usize), platform::rel(0x80B3_687Cu32));
    write_u32(platform::rel(0x80B6_F384usize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F354u32), platform::rel(0x80A1_6DF0u32), platform::rel(0x80B6_F348u32), local_40, local_3c, local_50, local_4c, local_48);
    let global_28 = read_u32(platform::rel(0x80B3_67D0usize));
    let global_29 = read_u32(platform::rel(0x80B3_67D4usize));
    let global_30 = read_u32(platform::rel(0x80B3_67D8usize));
    let global_31 = read_u32(platform::rel(0x80B3_67DCusize));
    let global_32 = read_u32(platform::rel(0x80B3_67E0usize));
    let global_33 = read_u32(platform::rel(0x80B3_67E4usize));
    let global_34 = read_u32(platform::rel(0x80B3_67E8usize));
    let global_35 = read_u32(platform::rel(0x80B3_67ECusize));
    let global_36 = read_u32(platform::rel(0x80B3_67F0usize));
    write_u32(stack + 0x10, global_28);
    write_u32(stack + 0x14, global_29);
    write_u32(stack + 0x18, global_30);
    write_u32(stack + 0x1C, global_31);
    write_u32(stack + 0x20, global_32);
    write_u32(stack + 0x24, global_33);
    write_u32(stack + 0x28, global_34);
    write_u32(stack + 0x2C, global_35);
    write_u32(stack + 0x30, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_6E50usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B3_67E8u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B6_F394u32), platform::rel(0x80B3_6858u32));
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u32(platform::rel(0x80B6_F3A0usize), local_30);
    write_u32(platform::rel(0x80B6_F3A4usize), local_34);
    write_u32(platform::rel(0x80B6_F3A8usize), local_38);
    write_u32(platform::rel(0x80B6_F3ACusize), local_24);
    write_u32(platform::rel(0x80B6_F3B0usize), local_28);
    write_u32(platform::rel(0x80B6_F3B4usize), local_2c);
    write_u32(platform::rel(0x80B6_F3B8usize), local_18);
    write_u32(platform::rel(0x80B6_F3BCusize), local_1c);
    write_u32(platform::rel(0x80B6_F3C0usize), local_20);
    write_u32(platform::rel(0x80B6_F394usize), platform::rel(0x80B3_687Cu32));
    write_u32(platform::rel(0x80B6_F3C4usize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F394u32), platform::rel(0x80A1_6DF0u32), platform::rel(0x80B6_F388u32), local_1c, local_18, local_2c, local_28, local_24);
    let global_37 = read_f32(platform::rel(0x80B2_B174usize));
    let global_38 = read_f32(platform::rel(0x80B2_B204usize));
    let global_39 = read_f32(platform::rel(0x80B2_B170usize));
    let global_40 = read_f32(platform::rel(0x80B2_B168usize));
    write_f32(platform::rel(0x80B3_63CCusize), global_37);
    write_f32(platform::rel(0x80B3_63D0usize), global_38);
    write_f32(platform::rel(0x80B3_63D4usize), global_39);
    write_f32(platform::rel(0x80B3_63D8usize), global_40);
    write_f32(stack + 8, global_37);
    write_f32(stack + 0xC, global_38);
    write_f32(stack, global_39);
    write_f32(stack + 4, global_40);
    platform::rel(0x80B3_63CCu32)
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A16E70` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a16f50_80a16e70(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_6F50usize), field_30);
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
/// - Address: `0x80A170C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a170c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80A17330` (`d_enemiesNP`), 124 bytes.
pub unsafe fn call_800b56e0_80a17330(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B280usize));
    let global_2 = read_f32(platform::rel(0x80B2_B284usize));
    let global_3 = read_u32(platform::rel(0x80B2_B270usize));
    let global_4 = read_u32(platform::rel(0x80B2_B274usize));
    let global_5 = read_u32(platform::rel(0x80B2_B278usize));
    let global_6 = read_u32(platform::rel(0x80B2_B27Cusize));
    write_u32(stack + 0x10, global_3);
    write_u32(stack + 0x14, global_4);
    write_u32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, global_6);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_2);
    write_f32(stack + 0xC, global_2);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (stack + 0x10) as u32, stack as u32, field_349, platform::rel(0x80B2_B270u32), global_4, global_3, global);
    result.leading_zeros() >> 5
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A173B0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_801472b0_80a173b0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    call3(0x8014_72B0, object_4 as u32, 0x1E, 0);
    let field_6c4 = read_u32(this + 0x6C4);
    if arg4 == field_6c4 {
        let field_b0 = read_f32(object_4 + 0xB0);
        let field_b0_2 = read_f32(this + 0xB0);
        let field_e8 = read_f32(object_4 + 0xE8);
        if field_b0 > field_b0_2 {
            let global = read_f32(platform::rel(0x80B2_B288usize));
            let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
            method_call(object_4 as u32, field_e8, global);
            return 1;
        }
        let global_2 = read_f32(platform::rel(0x80B2_B28Cusize));
        let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
        method_call(object_4 as u32, field_e8, global_2);
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_B290usize));
        let global_4 = read_f32(platform::rel(0x80B2_B294usize));
        let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
        method_call(object_4 as u32, global_3, global_4);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17470` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17470() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17480` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17480() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A17490` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a17490(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    0
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A174C0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a174c0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A174F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a174f0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A17500` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a17500() -> u32 {
    0
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A17510` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_0_80a17510(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x80B2_B264usize));
    write_f32(arg4, fadds(f64::from(field_0), f64::from(global)));
    write_u16(arg5 + 4, 0xC000);
    platform::rel(0x80B3_0000u32)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A17530` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_b8_80a17530(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    fsubs(f64::from(field_ac), f64::from(field_b8))
}

/// Stores to `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80A17540` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ac_80a17540(this: usize, value1: f32) {
    let field_5e8 = read_f32(this + 0x5E8);
    write_f32(this + 0xAC, fsubs(f64::from(field_5e8), f64::from(value1)));
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A175F0` (`d_enemiesNP`), 224 bytes.
pub unsafe fn create_80a175f0() -> u32 {
    let result = call1(0x8016_28C0, 0x6D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1BF8);
        call2(0x8006_9020, result.wrapping_add(0x524), 0x8030_1BF8);
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x590) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x594));
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5B0) as usize, 0);
        write_u32(result.wrapping_add(0x5B4) as usize, 0);
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C4));
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x608));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_6BA8u32));
    }
    result
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80A177D0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn call_800b56e0_80a177d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B310usize));
    let global_2 = read_f32(platform::rel(0x80B2_B314usize));
    let global_3 = read_u32(platform::rel(0x80B2_B300usize));
    let global_4 = read_u32(platform::rel(0x80B2_B304usize));
    let global_5 = read_u32(platform::rel(0x80B2_B308usize));
    let global_6 = read_u32(platform::rel(0x80B2_B30Cusize));
    write_u32(stack + 0x10, global_3);
    write_u32(stack + 0x14, global_4);
    write_u32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, global_6);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_2);
    write_f32(stack + 0xC, global_2);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (stack + 0x10) as u32, stack as u32, field_349, platform::rel(0x80B2_B300u32), global_4, global_3, global);
    result.leading_zeros() >> 5
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A17850` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_801472b0_80a17850(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    call3(0x8014_72B0, object_4 as u32, 0x1E, 0);
    let field_6c4 = read_u32(this + 0x6C4);
    if arg4 == field_6c4 {
        let field_b0 = read_f32(object_4 + 0xB0);
        let field_b0_2 = read_f32(this + 0xB0);
        let field_e8 = read_f32(object_4 + 0xE8);
        if field_b0 > field_b0_2 {
            let global = read_f32(platform::rel(0x80B2_B318usize));
            let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
            method_call(object_4 as u32, field_e8, global);
            return 1;
        }
        let global_2 = read_f32(platform::rel(0x80B2_B31Cusize));
        let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
        method_call(object_4 as u32, field_e8, global_2);
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_B320usize));
        let global_4 = read_f32(platform::rel(0x80B2_B324usize));
        let method_call = platform::guest_fn!(0x8012_8EA0, fn(u32, f32, f32) -> u32);
        method_call(object_4 as u32, global_3, global_4);
    }
    1
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A17910` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_b8_80a17910(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    fsubs(f64::from(field_ac), f64::from(field_b8))
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A17920` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_0_80a17920(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x80B2_B328usize));
    write_f32(arg4, fsubs(f64::from(field_0), f64::from(global)));
    write_u16(arg5 + 4, 0x4000);
    platform::rel(0x80B3_0000u32)
}

/// Stores to `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80A17940` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ac_80a17940(this: usize, value1: f32) {
    let field_5e8 = read_f32(this + 0x5E8);
    write_f32(this + 0xAC, fadds(f64::from(field_5e8), f64::from(value1)));
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A179F0` (`d_enemiesNP`), 224 bytes.
pub unsafe fn create_80a179f0() -> u32 {
    let result = call1(0x8016_28C0, 0x6D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1BF8);
        call2(0x8006_9020, result.wrapping_add(0x524), 0x8030_1BF8);
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x590) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x594));
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5B0) as usize, 0);
        write_u32(result.wrapping_add(0x5B4) as usize, 0);
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C4));
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x608));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_6E58u32));
    }
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17BC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17bc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17BD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17bd0() {
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80A17BE0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn call_800b56e0_80a17be0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B3A8usize));
    let global_2 = read_f32(platform::rel(0x80B2_B3ACusize));
    let global_3 = read_u32(platform::rel(0x80B2_B398usize));
    let global_4 = read_u32(platform::rel(0x80B2_B39Cusize));
    let global_5 = read_u32(platform::rel(0x80B2_B3A0usize));
    let global_6 = read_u32(platform::rel(0x80B2_B3A4usize));
    write_u32(stack + 0x10, global_3);
    write_u32(stack + 0x14, global_4);
    write_u32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, global_6);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_2);
    write_f32(stack + 0xC, global_2);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (stack + 0x10) as u32, stack as u32, field_349, platform::rel(0x80B2_B398u32), global_4, global_3, global);
    result.leading_zeros() >> 5
}

/// Stores 2 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80A17C60` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4_80a17c60(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let field_4 = read_f32(arg4 + 4);
    let global = read_f32(platform::rel(0x80B2_B390usize));
    write_f32(arg4 + 4, fadds(f64::from(field_4), f64::from(global)));
    write_u16(arg5 + 4, 0);
    platform::rel(0x80B3_0000u32)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A17C80` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_bc_80a17c80(this: usize) -> f32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    fsubs(f64::from(field_b0), f64::from(field_bc))
}

/// Stores to `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80A17C90` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_b0_80a17c90(this: usize, value1: f32) {
    let field_5ec = read_f32(this + 0x5EC);
    write_f32(this + 0xB0, fsubs(f64::from(field_5ec), f64::from(value1)));
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A17D40` (`d_enemiesNP`), 224 bytes.
pub unsafe fn create_80a17d40() -> u32 {
    let result = call1(0x8016_28C0, 0x6D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1BF8);
        call2(0x8006_9020, result.wrapping_add(0x524), 0x8030_1BF8);
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x590) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x594));
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5B0) as usize, 0);
        write_u32(result.wrapping_add(0x5B4) as usize, 0);
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C4));
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x608));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_7108u32));
    }
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17F10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17f10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A17F20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a17f20() {
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80A17F30` (`d_enemiesNP`), 124 bytes.
pub unsafe fn call_800b56e0_80a17f30(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B428usize));
    let global_2 = read_f32(platform::rel(0x80B2_B42Cusize));
    let global_3 = read_u32(platform::rel(0x80B2_B418usize));
    let global_4 = read_u32(platform::rel(0x80B2_B41Cusize));
    let global_5 = read_u32(platform::rel(0x80B2_B420usize));
    let global_6 = read_u32(platform::rel(0x80B2_B424usize));
    write_u32(stack + 0x10, global_3);
    write_u32(stack + 0x14, global_4);
    write_u32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, global_6);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_2);
    write_f32(stack + 0xC, global_2);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (stack + 0x10) as u32, stack as u32, field_349, platform::rel(0x80B2_B418u32), global_4, global_3, global);
    result.leading_zeros() >> 5
}

/// Stores 2 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80A17FB0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4_80a17fb0(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let field_4 = read_f32(arg4 + 4);
    let global = read_f32(platform::rel(0x80B2_B430usize));
    write_f32(arg4 + 4, fsubs(f64::from(field_4), f64::from(global)));
    write_u16(arg5 + 4, 0x8000);
    platform::rel(0x80B3_0000u32)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A17FD0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_bc_80a17fd0(this: usize) -> f32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    fsubs(f64::from(field_b0), f64::from(field_bc))
}

/// Stores to `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80A17FE0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_b0_80a17fe0(this: usize, value1: f32) {
    let field_5ec = read_f32(this + 0x5EC);
    write_f32(this + 0xB0, fadds(f64::from(field_5ec), f64::from(value1)));
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A18090` (`d_enemiesNP`), 212 bytes.
pub unsafe fn create_80a18090() -> u32 {
    let result = call1(0x8016_28C0, 0x6A8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_73E8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_73E8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x590) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x594));
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5B0) as usize, 0);
        write_u32(result.wrapping_add(0x5B4) as usize, 0);
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C4));
        write_u32(result.wrapping_add(0x5B8) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5E0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x5F0));
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A181D0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_80a18280_80a181d0(this: usize) -> u32 {
    call1(platform::rel(0x80A1_8280usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_B494usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x5E4, field_ac);
    write_f32(this + 0x5E8, field_b0);
    write_f32(this + 0x5EC, field_b4);
    write_u32(this + 0x698, field_4 & 0xFF);
    write_u32(this + 0x69C, (field_4 >> 8) & 0xFF);
    write_u32(this + 0x694, (field_4.rotate_left(20) & 0xFF0).wrapping_sub((field_4 >> 16) & 0xFF));
    let method_call = platform::guest_fn!(platform::rel(0x80A1_86A0usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, (field_4 >> 16) & 0xFF, (field_4 >> 8) & 0xFF, field_4 & 0xFF, field_b0, field_ac, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B6_F3D4u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18450` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a18650_80a18450(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A1_8650usize), this as u32);
    call1(platform::rel(0x80A1_8560usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A184D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a184d0() {
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80A184E0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8008c380_80a184e0(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x5F0));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18510` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8008c2c0_80a18510(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(0x8008_C2C0, arg3.wrapping_add(0x5F0));
    }
    let result_2 = call2(0x8009_5480, arg3, arg4);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A188A0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_virtual_80a188a0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_2d = u32::from(read_u8(arg5 + 0x2D));
    let chosen: u32;
    if field_2d == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x130) as usize;
        let result = call1(method_3, this as u32);
        if result == 0 {
            let field_2d_2 = u32::from(read_u8(arg5 + 0x2D));
            let chosen_2: u32;
            if field_2d_2 == 2 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0x134) as usize;
                let result_2 = call3(method_2, this as u32, arg4, arg5 as u32);
                if result_2 == 0 {
                    return 0;
                }
                chosen_2 = 1;
            } else {
                chosen_2 = 0;
            }
            return chosen_2;
        }
        chosen = 1;
    } else {
        let field_2d_3 = u32::from(read_u8(arg5 + 0x2D));
        let chosen_3: u32;
        if field_2d_3 == 2 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_3 + 0x134) as usize;
            let result_3 = call3(method, this as u32, arg4, arg5 as u32);
            if result_3 == 0 {
                return 0;
            }
            chosen_3 = 1;
        } else {
            chosen_3 = 0;
        }
        chosen = chosen_3;
    }
    chosen
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A18950` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a18950(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A18980` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a18980(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A189B0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_virtual_80a189b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x2C) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B6_F3D4u32));
    if result_2 != 0 {
        let field_694 = read_u32(this + 0x694);
        write_u16(this + 0x500, field_694 as u16);
    } else {
        let field_69c = read_u32(this + 0x69C);
        write_u16(this + 0x500, field_69c as u16);
    }
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18a20() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18A30` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80a18880_80a18a30(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A1_8880usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method_2, this as u32, platform::rel(0x80B6_F514u32));
        chosen = result_2;
    } else {
        let field_500 = u32::from(read_u16(this + 0x500));
        let chosen_2: u32;
        if field_500 == 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let result_3 = call2(method, this as u32, platform::rel(0x80B6_F454u32));
            chosen_2 = result_3;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 2 fields, starting at `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A18AB0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_10c_80a18ab0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B498usize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18AD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18ad0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18C20` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_80a18790_80a18c20(this: usize) -> u32 {
    let field_698 = read_u32(this + 0x698);
    write_u16(this + 0x500, field_698 as u16);
    call1(platform::rel(0x80A1_8790usize), this as u32);
    call1(platform::rel(0x80A1_8770usize), this as u32);
    let result_3 = call1(platform::rel(0x80A1_8800usize), this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18C70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18c70() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18C80` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80a18880_80a18c80(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A1_8880usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method_2, this as u32, platform::rel(0x80B6_F514u32));
        chosen = result_2;
    } else {
        let field_500 = u32::from(read_u16(this + 0x500));
        let chosen_2: u32;
        if field_500 == 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let result_3 = call2(method, this as u32, platform::rel(0x80B6_F4D4u32));
            chosen_2 = result_3;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A18D00` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80a18d00(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B498usize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18D10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18d10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18D20` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80a18880_80a18d20(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A1_8880usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method, this as u32, platform::rel(0x80B6_F514u32));
        chosen = result_2;
    } else {
        let result_3 = call1(platform::rel(0x80A1_8750usize), this as u32);
        let field_b0 = read_f32(this + 0xB0);
        let field_10c = read_f32(this + 0x10C);
        let field_5e8 = read_f32(this + 0x5E8);
        write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_10c)));
        let chosen_2: u32;
        if fadds(f64::from(field_b0), f64::from(field_10c)) >= field_5e8 {
            write_f32(this + 0xB0, field_5e8);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
            let result_4 = method_call(this as u32, platform::rel(0x80B6_F414u32), fadds(f64::from(field_b0), f64::from(field_10c)), field_b0);
            chosen_2 = result_4;
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A18DC0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80a18dc0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_B498usize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18DD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18dd0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18DE0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a18860_80a18de0(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A1_8860usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method, this as u32, platform::rel(0x80B6_F414u32));
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A18E80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a18e80() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A18ED0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a18ed0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A18EE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a18ee0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A18EF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a18ef0() -> u32 {
    0
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A18F00` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c260_80a18f00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x5F0), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x5B8), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x588), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80A18FA0` (`d_enemiesNP`), 1296 bytes.
pub unsafe fn step_through_80a18170_80a18fa0() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_76B0usize));
    let global_2 = read_u32(platform::rel(0x80B3_76B4usize));
    let global_3 = read_u32(platform::rel(0x80B3_76B8usize));
    let global_4 = read_u32(platform::rel(0x80B3_76BCusize));
    let global_5 = read_u32(platform::rel(0x80B3_76C0usize));
    let global_6 = read_u32(platform::rel(0x80B3_76C4usize));
    let global_7 = read_u32(platform::rel(0x80B3_76C8usize));
    let global_8 = read_u32(platform::rel(0x80B3_76CCusize));
    let global_9 = read_u32(platform::rel(0x80B3_76D0usize));
    write_u32(stack + 0xB4, global);
    write_u32(stack + 0xB8, global_2);
    write_u32(stack + 0xBC, global_3);
    write_u32(stack + 0xC0, global_4);
    write_u32(stack + 0xC4, global_5);
    write_u32(stack + 0xC8, global_6);
    write_u32(stack + 0xCC, global_7);
    write_u32(stack + 0xD0, global_8);
    write_u32(stack + 0xD4, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_8170usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B3_76C8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B6_F3D4u32), platform::rel(0x80B3_7788u32));
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B6_F3E0usize), local_d4);
    write_u32(platform::rel(0x80B6_F3E4usize), local_d8);
    write_u32(platform::rel(0x80B6_F3E8usize), local_dc);
    write_u32(platform::rel(0x80B6_F3ECusize), local_c8);
    write_u32(platform::rel(0x80B6_F3F0usize), local_cc);
    write_u32(platform::rel(0x80B6_F3F4usize), local_d0);
    write_u32(platform::rel(0x80B6_F3F8usize), local_bc);
    write_u32(platform::rel(0x80B6_F3FCusize), local_c0);
    write_u32(platform::rel(0x80B6_F400usize), local_c4);
    write_u32(platform::rel(0x80B6_F3D4usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F404usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F3D4u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F3C8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B3_76D4usize));
    let global_11 = read_u32(platform::rel(0x80B3_76D8usize));
    let global_12 = read_u32(platform::rel(0x80B3_76DCusize));
    let global_13 = read_u32(platform::rel(0x80B3_76E0usize));
    let global_14 = read_u32(platform::rel(0x80B3_76E4usize));
    let global_15 = read_u32(platform::rel(0x80B3_76E8usize));
    let global_16 = read_u32(platform::rel(0x80B3_76ECusize));
    let global_17 = read_u32(platform::rel(0x80B3_76F0usize));
    let global_18 = read_u32(platform::rel(0x80B3_76F4usize));
    write_u32(stack + 0x90, global_10);
    write_u32(stack + 0x94, global_11);
    write_u32(stack + 0x98, global_12);
    write_u32(stack + 0x9C, global_13);
    write_u32(stack + 0xA0, global_14);
    write_u32(stack + 0xA4, global_15);
    write_u32(stack + 0xA8, global_16);
    write_u32(stack + 0xAC, global_17);
    write_u32(stack + 0xB0, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_8180usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B3_76ECu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B6_F414u32), platform::rel(0x80B3_77ACu32));
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B6_F420usize), local_b0);
    write_u32(platform::rel(0x80B6_F424usize), local_b4);
    write_u32(platform::rel(0x80B6_F428usize), local_b8);
    write_u32(platform::rel(0x80B6_F42Cusize), local_a4);
    write_u32(platform::rel(0x80B6_F430usize), local_a8);
    write_u32(platform::rel(0x80B6_F434usize), local_ac);
    write_u32(platform::rel(0x80B6_F438usize), local_98);
    write_u32(platform::rel(0x80B6_F43Cusize), local_9c);
    write_u32(platform::rel(0x80B6_F440usize), local_a0);
    write_u32(platform::rel(0x80B6_F414usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F444usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F414u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F408u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B3_76F8usize));
    let global_20 = read_u32(platform::rel(0x80B3_76FCusize));
    let global_21 = read_u32(platform::rel(0x80B3_7700usize));
    let global_22 = read_u32(platform::rel(0x80B3_7704usize));
    let global_23 = read_u32(platform::rel(0x80B3_7708usize));
    let global_24 = read_u32(platform::rel(0x80B3_770Cusize));
    let global_25 = read_u32(platform::rel(0x80B3_7710usize));
    let global_26 = read_u32(platform::rel(0x80B3_7714usize));
    let global_27 = read_u32(platform::rel(0x80B3_7718usize));
    write_u32(stack + 0x6C, global_19);
    write_u32(stack + 0x70, global_20);
    write_u32(stack + 0x74, global_21);
    write_u32(stack + 0x78, global_22);
    write_u32(stack + 0x7C, global_23);
    write_u32(stack + 0x80, global_24);
    write_u32(stack + 0x84, global_25);
    write_u32(stack + 0x88, global_26);
    write_u32(stack + 0x8C, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_8190usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B3_7710u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B6_F454u32), platform::rel(0x80B3_77D0u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B6_F460usize), local_8c);
    write_u32(platform::rel(0x80B6_F464usize), local_90);
    write_u32(platform::rel(0x80B6_F468usize), local_94);
    write_u32(platform::rel(0x80B6_F46Cusize), local_80);
    write_u32(platform::rel(0x80B6_F470usize), local_84);
    write_u32(platform::rel(0x80B6_F474usize), local_88);
    write_u32(platform::rel(0x80B6_F478usize), local_74);
    write_u32(platform::rel(0x80B6_F47Cusize), local_78);
    write_u32(platform::rel(0x80B6_F480usize), local_7c);
    write_u32(platform::rel(0x80B6_F454usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F484usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F454u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F448u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B3_771Cusize));
    let global_29 = read_u32(platform::rel(0x80B3_7720usize));
    let global_30 = read_u32(platform::rel(0x80B3_7724usize));
    let global_31 = read_u32(platform::rel(0x80B3_7728usize));
    let global_32 = read_u32(platform::rel(0x80B3_772Cusize));
    let global_33 = read_u32(platform::rel(0x80B3_7730usize));
    let global_34 = read_u32(platform::rel(0x80B3_7734usize));
    let global_35 = read_u32(platform::rel(0x80B3_7738usize));
    let global_36 = read_u32(platform::rel(0x80B3_773Cusize));
    write_u32(stack + 0x48, global_28);
    write_u32(stack + 0x4C, global_29);
    write_u32(stack + 0x50, global_30);
    write_u32(stack + 0x54, global_31);
    write_u32(stack + 0x58, global_32);
    write_u32(stack + 0x5C, global_33);
    write_u32(stack + 0x60, global_34);
    write_u32(stack + 0x64, global_35);
    write_u32(stack + 0x68, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_81A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B3_7734u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B6_F494u32), platform::rel(0x80B3_77F4u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_F4A0usize), local_68);
    write_u32(platform::rel(0x80B6_F4A4usize), local_6c);
    write_u32(platform::rel(0x80B6_F4A8usize), local_70);
    write_u32(platform::rel(0x80B6_F4ACusize), local_5c);
    write_u32(platform::rel(0x80B6_F4B0usize), local_60);
    write_u32(platform::rel(0x80B6_F4B4usize), local_64);
    write_u32(platform::rel(0x80B6_F4B8usize), local_50);
    write_u32(platform::rel(0x80B6_F4BCusize), local_54);
    write_u32(platform::rel(0x80B6_F4C0usize), local_58);
    write_u32(platform::rel(0x80B6_F494usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F4C4usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F494u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F488u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B3_7740usize));
    let global_38 = read_u32(platform::rel(0x80B3_7744usize));
    let global_39 = read_u32(platform::rel(0x80B3_7748usize));
    let global_40 = read_u32(platform::rel(0x80B3_774Cusize));
    let global_41 = read_u32(platform::rel(0x80B3_7750usize));
    let global_42 = read_u32(platform::rel(0x80B3_7754usize));
    let global_43 = read_u32(platform::rel(0x80B3_7758usize));
    let global_44 = read_u32(platform::rel(0x80B3_775Cusize));
    let global_45 = read_u32(platform::rel(0x80B3_7760usize));
    write_u32(stack + 0x24, global_37);
    write_u32(stack + 0x28, global_38);
    write_u32(stack + 0x2C, global_39);
    write_u32(stack + 0x30, global_40);
    write_u32(stack + 0x34, global_41);
    write_u32(stack + 0x38, global_42);
    write_u32(stack + 0x3C, global_43);
    write_u32(stack + 0x40, global_44);
    write_u32(stack + 0x44, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_81B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B3_7758u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B6_F4D4u32), platform::rel(0x80B3_781Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F4E0usize), local_44);
    write_u32(platform::rel(0x80B6_F4E4usize), local_48);
    write_u32(platform::rel(0x80B6_F4E8usize), local_4c);
    write_u32(platform::rel(0x80B6_F4ECusize), local_38);
    write_u32(platform::rel(0x80B6_F4F0usize), local_3c);
    write_u32(platform::rel(0x80B6_F4F4usize), local_40);
    write_u32(platform::rel(0x80B6_F4F8usize), local_2c);
    write_u32(platform::rel(0x80B6_F4FCusize), local_30);
    write_u32(platform::rel(0x80B6_F500usize), local_34);
    write_u32(platform::rel(0x80B6_F4D4usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F504usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F4D4u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F4C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B3_7764usize));
    let global_47 = read_u32(platform::rel(0x80B3_7768usize));
    let global_48 = read_u32(platform::rel(0x80B3_776Cusize));
    let global_49 = read_u32(platform::rel(0x80B3_7770usize));
    let global_50 = read_u32(platform::rel(0x80B3_7774usize));
    let global_51 = read_u32(platform::rel(0x80B3_7778usize));
    let global_52 = read_u32(platform::rel(0x80B3_777Cusize));
    let global_53 = read_u32(platform::rel(0x80B3_7780usize));
    let global_54 = read_u32(platform::rel(0x80B3_7784usize));
    write_u32(stack, global_46);
    write_u32(stack + 4, global_47);
    write_u32(stack + 8, global_48);
    write_u32(stack + 0xC, global_49);
    write_u32(stack + 0x10, global_50);
    write_u32(stack + 0x14, global_51);
    write_u32(stack + 0x18, global_52);
    write_u32(stack + 0x1C, global_53);
    write_u32(stack + 0x20, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_81C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B3_777Cu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B6_F514u32), platform::rel(0x80B3_7844u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F520usize), local_20);
    write_u32(platform::rel(0x80B6_F524usize), local_24);
    write_u32(platform::rel(0x80B6_F528usize), local_28);
    write_u32(platform::rel(0x80B6_F52Cusize), local_14);
    write_u32(platform::rel(0x80B6_F530usize), local_18);
    write_u32(platform::rel(0x80B6_F534usize), local_1c);
    write_u32(platform::rel(0x80B6_F538usize), local_8);
    write_u32(platform::rel(0x80B6_F53Cusize), local_c);
    write_u32(platform::rel(0x80B6_F540usize), local_10);
    write_u32(platform::rel(0x80B6_F514usize), platform::rel(0x80B3_786Cu32));
    write_u32(platform::rel(0x80B6_F544usize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B6_F514u32), platform::rel(0x80A1_9510u32), platform::rel(0x80B6_F508u32), local_c, local_8, local_1c, local_18, local_14);
    result_18
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A19570` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a19650_80a19570(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_9650usize), field_30);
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
/// - Address: `0x80A197C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a197c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A19950` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_80a19a70_80a19950(this: usize) -> u32 {
    call1(platform::rel(0x80A1_9A70usize), this as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 1 == 1 {
        let field_ac = read_f32(this + 0xAC);
        let global = read_f32(platform::rel(0x80B2_B4F4usize));
        write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global)));
    }
    let field_4_2 = read_u32(this + 4);
    if (field_4_2 >> 5) & 1 == 1 {
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B2_B4F4usize));
        write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global_2)));
    }
    let field_4_3 = read_u32(this + 4);
    let global_3 = read_f32(platform::rel(0x80B2_B4C0usize));
    let field_7fbd44e0 = read_f32(((field_4_3.rotate_left(2) & 4).wrapping_sub(0x7FBD_44E0)) as usize);
    let global_4 = read_f32(platform::rel(0x80B2_B4F4usize));
    write_u8(this + 0x391, (field_4_3 & 1) as u8);
    write_f32(this + 0xB4, field_7fbd44e0);
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_3);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_3);
    write_u16(this + 0x102, 0);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 0, 1, 1, global_3, field_7fbd44e0);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x5E8, field_ac_2);
    write_f32(this + 0x5EC, field_b0_2);
    write_f32(this + 0x5F0, field_b4);
    write_u8(this + 0x36D, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x280) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0_2, field_ac_2);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A19CE0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a19ce0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A19D10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a19d10() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A19D20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a19d20() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A19D30` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_8008c3e0_80a19d30(this: usize) -> u32 {
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_B4C4u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_391 = u32::from(read_u8(this + 0x391));
    let global = read_f32(platform::rel(0x80B2_B4F8usize));
    let global_2 = read_f32(platform::rel(0x80B2_B4C0usize));
    let global_3 = read_f32(platform::rel(0x80B2_B4FCusize));
    let field_7fbd44e8 = u32::from(read_u8(object_391.wrapping_sub(0x7FBD_44E8) as usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(0x8042_BB0C);
    write_u8(this + 0x1E7, field_7fbd44e8 as u8);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_f32(this + 0x328, global_4);
    write_f32(this + 0x32C, global_5);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, platform::rel(0x80B6_F558u32), 0x8043_0000, 0x8043_0000, 0x8042_BB18, global_5, global_4, global_3, global_2);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A19F80` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_800b8700_80a19f80(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B508usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_724 = read_f32(this + 0x724);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x80B2_B504usize));
    write_u32(stack + 0x1C, 0);
    let global_3 = read_f32(platform::rel(0x80B2_B50Cusize));
    write_u32(stack + 0x20, 0);
    let global_4 = read_f32(platform::rel(0x80B2_B4C0usize));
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
    write_f32(stack + 0x10, fsubs(f64::from(fadds(f64::from(field_b0), f64::from(field_724))), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 0x1000);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(fadds(f64::from(field_b0), f64::from(field_724))), f64::from(global_2)));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, global_3, global, field_ac, fsubs(f64::from(fadds(f64::from(field_b0), f64::from(field_724))), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1A0A0` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_virtual_80a1a0a0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B6_F558u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_4 = read_u32(arg5 + 4) as usize;
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F4) as usize;
        let result_3 = call3(method_3, object_4 as u32, this as u32, 9);
        let chosen_2: u32;
        if result_3 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let result_4 = call2(method, this as u32, platform::rel(0x80B6_F598u32));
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
/// - Address: `0x80A1A280` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1a280() {
}

/// Stores to `+0x38E`.
///
/// # Original (untabled)
/// - Address: `0x80A1A390` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_38e_80a1a390(this: usize) {
    let field_38e = u32::from(read_u8(this + 0x38E));
    write_u8(this + 0x38E, (field_38e | 8) as u8);
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1A430` (`d_enemiesNP`), 380 bytes.
pub unsafe fn step_through_8023a0b0_80a1a430(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B3_7900u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_B4F8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_B4C0usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80B2_B4C0usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    let object_430 = u32::from(read_u8(this + 0x430));
    let field_7fbd3e60 = u32::from(read_u8(object_430.wrapping_sub(0x7FBD_3E60) as usize));
    let field_428 = read_u32(this + 0x428);
    let global_4 = read_f32(platform::rel(0x80B2_B4C0usize));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let field_420 = read_f32(this + 0x420);
    write_u32(stack + 8, 0x4330_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B520usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B520usize) + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_6 = read_f32(platform::rel(0x80B2_B4E8usize));
    let global_7 = read_f32(platform::rel(0x80B2_B4ECusize));
    let field_431 = u32::from(read_u8(this + 0x431));
    write_u32(this + 0x274, 0);
    write_u8(this + 0x459, object_430 as u8);
    write_f32(this + 0x11C, global_4);
    write_f32(this + 0x114, field_420);
    write_f32(this + 0xE8, (f64::from(fsubs(local_10, global_5)) * f64::from(global_6)) as f32);
    write_f32(this + 0xEC, global_7);
    let chosen: u32;
    if (field_428 as i32) >= 0 {
        let chosen_2: u32;
        if (field_431 as i8 as u32) <= 3 {
            let global_8 = read_f32(0x8042_CC88);
            let global_9 = read_u32(0x8042_A050);
            let global_10 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_7 = method_call(global_9, this as u32, field_428, field_431 as i8 as u32, 0x8043_0000, 0, global_8, global_10, fsubs(local_10, global_5), field_420);
            chosen_2 = result_7;
        } else {
            let chosen_3: u32;
            if (field_431 as i8 as u32) == 0x32 {
                let global_11 = read_f32(platform::rel(0x80B2_B510usize));
                let global_12 = read_u32(0x8042_A050);
                let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_8 = method_call(global_12, this as u32, field_428, field_431 as i8 as u32, object_430, 0, global_4, global_11, fsubs(local_10, global_5), field_420);
                chosen_3 = result_8;
            } else {
                chosen_3 = platform::rel(0x80B2_B4E8u32);
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80B2_B4E8u32);
    }
    let field_391 = u32::from(read_u8(this + 0x391));
    if field_391 == 1 {
        let global_13 = read_f32(platform::rel(0x80B2_B514usize));
        write_f32(this + 0xB4, global_13);
    } else {
        let global_14 = read_f32(platform::rel(0x80B2_B518usize));
        write_f32(this + 0xB4, global_14);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1A5B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1a5b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1A5C0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_8006cde0_80a1a5c0(this: usize) -> u32 {
    let object_459 = u32::from(read_u8(this + 0x459));
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_7fbd3e60 = u32::from(read_u8(object_459.wrapping_sub(0x7FBD_3E60) as usize));
    write_u16(this + 0x100, field_100.wrapping_sub(0x64) as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, (field_102.wrapping_add(((field_7fbd3e60 as i8 as u32).wrapping_mul(0x9C4)) as i16 as u32)) as u16);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call3(method, (this + 0x544) as u32, ((field_7fbd3e60 as i8 as u32).wrapping_mul(0x9C4)) as i16 as u32, field_7fbd3e60 as i8 as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_B4F8usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0xAC) as u32, global);
    result_4
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1A650` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1a650() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A1A660` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a1a660() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A1A670` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a1a670() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1A680` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_8016d4b0_80a1a680(this: usize, arg4: u32) {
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
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1A750` (`d_enemiesNP`), 664 bytes.
pub unsafe fn step_through_8015f7c0_80a1a750() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_7BB8usize));
    let global_2 = read_u32(platform::rel(0x80B3_7BBCusize));
    let global_3 = read_u32(platform::rel(0x80B3_7BC0usize));
    let global_4 = read_u32(platform::rel(0x80B3_7BC4usize));
    let global_5 = read_u32(platform::rel(0x80B3_7BC8usize));
    let global_6 = read_u32(platform::rel(0x80B3_7BCCusize));
    let global_7 = read_u32(platform::rel(0x80B3_7BD0usize));
    let global_8 = read_u32(platform::rel(0x80B3_7BD4usize));
    let global_9 = read_u32(platform::rel(0x80B3_7BD8usize));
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
    method_call(platform::rel(0x80B6_F558u32), platform::rel(0x80B3_7C24u32), platform::rel(0x80B3_7BD0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_F558usize), platform::rel(0x80B3_7CB4u32));
    write_u32(platform::rel(0x80B6_F564usize), local_68);
    write_u32(platform::rel(0x80B6_F568usize), local_6c);
    write_u32(platform::rel(0x80B6_F56Cusize), local_70);
    write_u32(platform::rel(0x80B6_F570usize), local_5c);
    write_u32(platform::rel(0x80B6_F574usize), local_60);
    write_u32(platform::rel(0x80B6_F578usize), local_64);
    write_u32(platform::rel(0x80B6_F57Cusize), local_50);
    write_u32(platform::rel(0x80B6_F580usize), local_54);
    write_u32(platform::rel(0x80B6_F584usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F558u32), platform::rel(0x80A1_A9F0u32), platform::rel(0x80B6_F548u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B3_7BDCusize));
    let global_11 = read_u32(platform::rel(0x80B3_7BE0usize));
    let global_12 = read_u32(platform::rel(0x80B3_7BE4usize));
    let global_13 = read_u32(platform::rel(0x80B3_7BE8usize));
    let global_14 = read_u32(platform::rel(0x80B3_7BECusize));
    let global_15 = read_u32(platform::rel(0x80B3_7BF0usize));
    let global_16 = read_u32(platform::rel(0x80B3_7BF4usize));
    let global_17 = read_u32(platform::rel(0x80B3_7BF8usize));
    let global_18 = read_u32(platform::rel(0x80B3_7BFCusize));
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
    method_call(platform::rel(0x80B6_F598u32), platform::rel(0x80B3_7C40u32), platform::rel(0x80B3_7BF4u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F598usize), platform::rel(0x80B3_7CB4u32));
    write_u32(platform::rel(0x80B6_F5A4usize), local_44);
    write_u32(platform::rel(0x80B6_F5A8usize), local_48);
    write_u32(platform::rel(0x80B6_F5ACusize), local_4c);
    write_u32(platform::rel(0x80B6_F5B0usize), local_38);
    write_u32(platform::rel(0x80B6_F5B4usize), local_3c);
    write_u32(platform::rel(0x80B6_F5B8usize), local_40);
    write_u32(platform::rel(0x80B6_F5BCusize), local_2c);
    write_u32(platform::rel(0x80B6_F5C0usize), local_30);
    write_u32(platform::rel(0x80B6_F5C4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F598u32), platform::rel(0x80A1_A9F0u32), platform::rel(0x80B6_F588u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B3_7C00usize));
    let global_20 = read_u32(platform::rel(0x80B3_7C04usize));
    let global_21 = read_u32(platform::rel(0x80B3_7C08usize));
    let global_22 = read_u32(platform::rel(0x80B3_7C0Cusize));
    let global_23 = read_u32(platform::rel(0x80B3_7C10usize));
    let global_24 = read_u32(platform::rel(0x80B3_7C14usize));
    let global_25 = read_u32(platform::rel(0x80B3_7C18usize));
    let global_26 = read_u32(platform::rel(0x80B3_7C1Cusize));
    let global_27 = read_u32(platform::rel(0x80B3_7C20usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A1_AAB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B3_7C18u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B6_F5D4u32), platform::rel(0x80B3_7C60u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F5E0usize), local_20);
    write_u32(platform::rel(0x80B6_F5E4usize), local_24);
    write_u32(platform::rel(0x80B6_F5E8usize), local_28);
    write_u32(platform::rel(0x80B6_F5ECusize), local_14);
    write_u32(platform::rel(0x80B6_F5F0usize), local_18);
    write_u32(platform::rel(0x80B6_F5F4usize), local_1c);
    write_u32(platform::rel(0x80B6_F5F8usize), local_8);
    write_u32(platform::rel(0x80B6_F5FCusize), local_c);
    write_u32(platform::rel(0x80B6_F600usize), local_10);
    write_u32(platform::rel(0x80B6_F5D4usize), platform::rel(0x80B3_7C80u32));
    write_u32(platform::rel(0x80B6_F604usize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B6_F5D4u32), platform::rel(0x80A1_AA50u32), platform::rel(0x80B6_F5C8u32), platform::rel(0x80B3_7C80u32), local_c, local_8, local_1c, local_18);
    result_7
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1AAC0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a1aba0_80a1aac0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A1_ABA0usize), field_30);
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
/// - Address: `0x80A1AD10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a1ad10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A1AE00` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a1ae00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1AFD0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80a1b2e0_80a1afd0(this: usize) -> u32 {
    let field_614 = u32::from(read_u16(this + 0x614));
    if field_614 == 0xFFFF {
        call1(platform::rel(0x80A1_B2E0usize), this as u32);
    } else {
        let field_4 = read_u32(this + 4);
        let field_610 = read_u32(this + 0x610);
        if (field_610 as i32) < ((((field_4 >> 12) & 0xF).wrapping_add(1)) as i32) {
            let result_2 = call3(platform::rel(0x80A1_B300usize), this as u32, (field_4 >> 12) & 0xF, field_610);
            if result_2 != 0 {
                let field_610_2 = read_u32(this + 0x610);
                write_u32(this + 0x610, field_610_2.wrapping_add(1));
            }
        }
        call1(platform::rel(0x80A1_B280usize), this as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1B050` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1b050() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1B480` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1b480() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1B490` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8015f9f0_80a1b490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x524) != 0 {
            if arg3.wrapping_add(0x590) != 0 {
                if arg3.wrapping_add(0x590) != 0 {
                    if arg3.wrapping_add(0x5D0) != 0 {
                        if arg3.wrapping_add(0x5D0) != 0 {
                            if arg3.wrapping_add(0x5E8) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5E8), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x594) != 0 {
                        if arg3.wrapping_add(0x594) != 0 {
                            if arg3.wrapping_add(0x5AC) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5AC), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x524), platform::rel(0x80A0_0240u32), 8, 7);
        }
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1B620` (`d_enemiesNP`), 396 bytes.
pub unsafe fn step_through_80077810_80a1b620(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B58Cusize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x5E8, field_ac);
    write_f32(this + 0x5EC, field_b0);
    write_f32(this + 0x5F0, global);
    write_u32(this + 0x5F4, field_4 & 0xF);
    if field_4 & 0xF == 1 {
        let global_2 = read_u32(0x8042_9DD0);
        write_u32(stack + 0x14, fctiwz(field_ac));
        let global_3 = u32::from(read_u8(0x8042_9D28));
        write_u32(stack + 0x1C, fctiwz(-field_b0));
        let local_1c = read_u32(stack + 0x14);
        let local_24 = read_u32(stack + 0x1C);
        let method_call = platform::guest_fn!(0x8007_7810, fn(u32, u32, u32, u32, f32, f32) -> u32);
        let result = method_call(global_2, local_1c & 0xFFFF, local_24 & 0xFFFF, global_3, 0.0, global);
        if result != 0 {
            write_u32(this + 0x5F4, 0);
        } else {
            let field_5f0 = read_f32(this + 0x5F0);
            let field_5ec = read_f32(this + 0x5EC);
            let field_5e8 = read_f32(this + 0x5E8);
            write_f32(stack, field_5e8);
            let global_4 = u32::from(read_u8(0x8042_9D28));
            write_f32(stack + 4, field_5ec);
            write_f32(stack + 8, field_5f0);
            let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call(0x235, this as u32, 0, stack as u32, 0, global_4, field_5ec, field_5e8);
        }
    }
    call1(platform::rel(0x80A1_B980usize), this as u32);
    let field_5f4 = read_u32(this + 0x5F4);
    let global_5 = read_f32(platform::rel(0x80B2_B590usize));
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0xC000);
    write_u16(this + 0x104, 0);
    write_u8(this + 0x36D, 0);
    if field_5f4 == 1 {
        let global_6 = read_f32(platform::rel(0x80B2_B594usize));
        write_f32(this + 0xDC, global_6);
        write_f32(this + 0xE0, global_6);
        write_f32(this + 0xE4, global_6);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B6_F618u32));
    } else {
        call2(platform::rel(0x80A1_BB30usize), this as u32, 0);
        call1(platform::rel(0x80A1_B910usize), this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B6_F658u32));
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1B7B0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a1b7b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1B800` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80a1b800(this: usize) -> u32 {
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

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1B900` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1b900() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1BBB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1bbb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1BBC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1bbc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1BCE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1bce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1BCF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1bcf0() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80A1BD00` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80a1bd00(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1BFC0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a1bfc0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A1C050` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a1c050(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1C5D0` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_8005f900_80a1c5d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_79c = read_u32(this + 0x79C);
    if field_79c & 2 != 0 {
        let field_38d = u32::from(read_u8(this + 0x38D));
        let result = call1(0x8005_F900, field_38d as i8 as u32);
        let field_1090 = read_u32(result.wrapping_add(0x1090) as usize);
        if (field_1090 as i8 as u32) == 3 {
            let field_7e4 = read_f32(this + 0x7E4);
            let field_7e0 = read_f32(this + 0x7E0);
            let global = read_u32(0x8042_9DD0);
            write_u32(stack + 0xC, fctiwz(field_7e0));
            write_u32(stack + 4, fctiwz(-field_7e4));
            let local_14 = read_u32(stack + 0xC);
            let local_c = read_u32(stack + 4);
            call5(0x8007_7860, global, local_14 & 0xFFFF, local_c & 0xFFFF, 0, 0);
        }
        call1(0x8016_2510, this as u32);
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x6C4) as u32);
        let field_660 = u32::from(read_u16(this + 0x660));
        if field_660 != 0 {
            write_u16(this + 0x660, field_660.wrapping_sub(1) as u16);
        }
        write_u8(this + 0x680, 0);
        write_u8(this + 0x668, 0xFF);
        write_u8(this + 0x66C, 0xFF);
        write_u8(this + 0x669, 0xFF);
        write_u8(this + 0x66D, 0xFF);
        write_u8(this + 0x66A, 0xFF);
        write_u8(this + 0x66E, 0xFF);
        write_u8(this + 0x66B, 0xFF);
        write_u8(this + 0x66F, 0xFF);
        call1(platform::rel(0x80A1_CCE0usize), this as u32);
        call1(platform::rel(0x80A1_CD70usize), this as u32);
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B2_B618usize));
        let field_ac = read_f32(this + 0xAC);
        let global_3 = read_f32(platform::rel(0x80B2_B614usize));
        let method_call = platform::guest_fn!(0x8001_46A0, fn(u32, f32, f32) -> u32);
        method_call((this + 0x698) as u32, fsubs(f64::from(field_ac), f64::from(global_3)), -(fadds(f64::from(global_2), f64::from(field_b0))));
        let field_dc = read_f32(this + 0xDC);
        let method_call = platform::guest_fn!(0x8001_46D0, fn(u32, f32) -> u32);
        method_call((this + 0x698) as u32, field_dc);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1C720` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1c720() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1C730` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a1c730(this: usize) -> u32 {
    let field_6bc = read_u32(this + 0x6BC);
    if field_6bc != 0 {
        let result = call2(0x8007_8520, field_6bc, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x6C4) as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1D370` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80a1c7a0_80a1d370(this: usize) -> u32 {
    call1(platform::rel(0x80A1_C7A0usize), this as u32);
    call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let field_7e0 = read_f32(this + 0x7E0);
    let global = read_f32(platform::rel(0x80B2_B614usize));
    let field_630 = read_f32(this + 0x630);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xAC, fadds(f64::from(global), f64::from(field_7e0)));
    let chosen: u32;
    if field_630 >= field_b0 {
        write_f32(this + 0xB0, field_630);
        let global_2 = read_f32(platform::rel(0x80B2_B61Cusize));
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        let method_call = platform::guest_fn!(platform::rel(0x80A1_D330usize), fn(u32, f32, f32, f32) -> u32);
        method_call(this as u32, field_630, fadds(f64::from(global), f64::from(field_7e0)), global);
        let result_4 = call1(0x8016_2510, this as u32);
        chosen = result_4;
    } else {
        chosen = platform::rel(0x80B3_0000u32);
    }
    chosen
}

/// Writes fixed values, starting at `+0x81C`.
///
/// # Original (untabled)
/// - Address: `0x80A1D400` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_81c_80a1d400(this: usize) {
    write_u8(this + 0x81C, 0);
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1D410` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_80a1c7a0_80a1d410(this: usize) -> u32 {
    call1(platform::rel(0x80A1_C7A0usize), this as u32);
    let field_7e0 = read_f32(this + 0x7E0);
    let global = read_f32(platform::rel(0x80B2_B614usize));
    let field_630 = read_f32(this + 0x630);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xAC, fadds(f64::from(global), f64::from(field_7e0)));
    let chosen: u32;
    let chosen_2: u32;
    if field_630 <= field_b0 {
        write_f32(this + 0xB0, field_630);
        let global_2 = read_f32(platform::rel(0x80B2_B61Cusize));
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        let method_call = platform::guest_fn!(platform::rel(0x80A1_CFB0usize), fn(u32, f32, f32, f32) -> u32);
        let result_2 = method_call(this as u32, field_630, fadds(f64::from(global), f64::from(field_7e0)), global);
        let chosen_3: u32;
        if result_2 != 0 {
            call1(platform::rel(0x80A1_D130usize), this as u32);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let result_4 = call2(method, this as u32, 0x8035_2AB4);
            chosen_3 = result_4;
        } else {
            call1(platform::rel(0x80A1_D330usize), this as u32);
            let result_6 = call1(0x8016_2510, this as u32);
            chosen_3 = result_6;
        }
        chosen = chosen_3;
        chosen_2 = 1;
    } else {
        chosen = platform::rel(0x80B3_0000u32);
        chosen_2 = 0;
    }
    let chosen_4: u32;
    if chosen_2 == 0 {
        let result_7 = call1(0x8006_DB30, (this + 0x1EC) as u32);
        if result_7 != 0 {
            write_u8(this + 0x81C, 1);
        }
        chosen_4 = result_7;
    } else {
        chosen_4 = chosen;
    }
    chosen_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1D680` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1d680() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A1D770` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a1d770() -> u32 {
    0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1D780` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8007f810_80a1d780(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8007_F810, (this + 0x6C4) as u32, 0xFFFF_FFFF);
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1D840` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a1d840() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_8728usize));
    let global_2 = read_u32(platform::rel(0x80B3_8734usize));
    let global_3 = read_u32(platform::rel(0x80B3_872Cusize));
    let global_4 = read_u32(platform::rel(0x80B3_8730usize));
    let global_5 = read_u32(platform::rel(0x80B3_8738usize));
    let global_6 = read_u32(platform::rel(0x80B3_873Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_8740usize));
    let global_8 = read_u32(platform::rel(0x80B3_8744usize));
    let global_9 = read_u32(platform::rel(0x80B3_8748usize));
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
    method_call(platform::rel(0x80B6_F698u32), platform::rel(0x80B3_874Cu32), platform::rel(0x80B3_8740u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F698usize), platform::rel(0x80B3_876Cu32));
    write_u32(platform::rel(0x80B6_F6A4usize), local_20);
    write_u32(platform::rel(0x80B6_F6A8usize), local_24);
    write_u32(platform::rel(0x80B6_F6ACusize), local_28);
    write_u32(platform::rel(0x80B6_F6B0usize), local_14);
    write_u32(platform::rel(0x80B6_F6B4usize), local_18);
    write_u32(platform::rel(0x80B6_F6B8usize), local_1c);
    write_u32(platform::rel(0x80B6_F6BCusize), local_8);
    write_u32(platform::rel(0x80B6_F6C0usize), local_c);
    write_u32(platform::rel(0x80B6_F6C4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B6_F698u32), platform::rel(0x80A1_D950u32), platform::rel(0x80B6_F688u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1D9B0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a1d9b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A1DA40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a1da40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A1DB50` (`d_enemiesNP`), 116 bytes.
pub unsafe fn create_80a1db50() -> u32 {
    let result = call1(0x8016_28C0, 0x730);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_87B8u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_87B8u32));
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        write_u32(result.wrapping_add(0x6C0) as usize, 0);
    }
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1DF90` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_80a1e990_80a1df90(this: usize) -> u32 {
    let field_71c = read_u32(this + 0x71C);
    if field_71c != 0 {
        call1(platform::rel(0x80A1_E990usize), this as u32);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method_5 = read_u32(object_394 + 0x10) as usize;
    call1(method_5, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(0x8002_17B0, this as u32);
    let field_71c_2 = read_u32(this + 0x71C);
    if field_71c_2 != 0 {
        let field_712 = read_u16(this + 0x712) as i16 as u32;
        write_u16(this + 0x710, field_712 as u16);
    }
    call1(platform::rel(0x80A1_E100usize), this as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_2 + 0x28) as usize;
    let result_6 = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result_6 as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_7 = call2(method_2, result_6, platform::rel(0x80B6_F718u32));
    if (0u32.wrapping_sub(result_7) | result_7) >> 31 == 0 {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_3 + 0x28) as usize;
        let result_8 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_8 as usize) as usize;
        let method_3 = read_u32(vtable_2 + 0x14) as usize;
        let result_9 = call2(method_3, result_8, platform::rel(0x80B6_F758u32));
        if (0u32.wrapping_sub(result_9) | result_9) >> 31 == 0 {
            return 1;
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A1E090` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a1e090() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1E0A0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a1e0a0(this: usize) -> u32 {
    let field_6bc = read_u32(this + 0x6BC);
    if field_6bc != 0 {
        let result = call2(0x8007_8520, field_6bc, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A1E7C0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a1e7c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_F718u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EDD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1edd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EDE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ede0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EE60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ee60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EE70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ee70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EF10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ef10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EF20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ef20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EF70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ef70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1EF80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1ef80() {
}

/// Calls `0x80A1E2A0`.
///
/// # Original (untabled)
/// - Address: `0x80A1EF90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a1e2a0_80a1ef90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A1_E2A0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1EFA0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_80161800_80a1efa0(this: usize, arg4: u32) {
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1F050` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80a1f050() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_8AA4usize));
    let global_2 = read_u32(platform::rel(0x80B3_8AA8usize));
    let global_3 = read_u32(platform::rel(0x80B3_8AACusize));
    let global_4 = read_u32(platform::rel(0x80B3_8AB0usize));
    let global_5 = read_u32(platform::rel(0x80B3_8AB4usize));
    let global_6 = read_u32(platform::rel(0x80B3_8AB8usize));
    let global_7 = read_u32(platform::rel(0x80B3_8ABCusize));
    let global_8 = read_u32(platform::rel(0x80B3_8AC0usize));
    let global_9 = read_u32(platform::rel(0x80B3_8AC4usize));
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
    method_call(platform::rel(0x80B6_F6D8u32), platform::rel(0x80B3_8B34u32), platform::rel(0x80B3_8ABCu32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B6_F6D8usize), platform::rel(0x80B3_8BC4u32));
    write_u32(platform::rel(0x80B6_F6E4usize), local_8c);
    write_u32(platform::rel(0x80B6_F6E8usize), local_90);
    write_u32(platform::rel(0x80B6_F6ECusize), local_94);
    write_u32(platform::rel(0x80B6_F6F0usize), local_80);
    write_u32(platform::rel(0x80B6_F6F4usize), local_84);
    write_u32(platform::rel(0x80B6_F6F8usize), local_88);
    write_u32(platform::rel(0x80B6_F6FCusize), local_74);
    write_u32(platform::rel(0x80B6_F700usize), local_78);
    write_u32(platform::rel(0x80B6_F704usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F6D8u32), platform::rel(0x80A1_F390u32), platform::rel(0x80B6_F6C8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B3_8AC8usize));
    let global_11 = read_u32(platform::rel(0x80B3_8ACCusize));
    let global_12 = read_u32(platform::rel(0x80B3_8AD0usize));
    let global_13 = read_u32(platform::rel(0x80B3_8AD4usize));
    let global_14 = read_u32(platform::rel(0x80B3_8AD8usize));
    let global_15 = read_u32(platform::rel(0x80B3_8ADCusize));
    let global_16 = read_u32(platform::rel(0x80B3_8AE0usize));
    let global_17 = read_u32(platform::rel(0x80B3_8AE4usize));
    let global_18 = read_u32(platform::rel(0x80B3_8AE8usize));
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
    method_call(platform::rel(0x80B6_F718u32), platform::rel(0x80B3_8B58u32), platform::rel(0x80B3_8AE0u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B6_F718usize), platform::rel(0x80B3_8BC4u32));
    write_u32(platform::rel(0x80B6_F724usize), local_68);
    write_u32(platform::rel(0x80B6_F728usize), local_6c);
    write_u32(platform::rel(0x80B6_F72Cusize), local_70);
    write_u32(platform::rel(0x80B6_F730usize), local_5c);
    write_u32(platform::rel(0x80B6_F734usize), local_60);
    write_u32(platform::rel(0x80B6_F738usize), local_64);
    write_u32(platform::rel(0x80B6_F73Cusize), local_50);
    write_u32(platform::rel(0x80B6_F740usize), local_54);
    write_u32(platform::rel(0x80B6_F744usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F718u32), platform::rel(0x80A1_F390u32), platform::rel(0x80B6_F708u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B3_8AECusize));
    let global_20 = read_u32(platform::rel(0x80B3_8AF0usize));
    let global_21 = read_u32(platform::rel(0x80B3_8AF4usize));
    let global_22 = read_u32(platform::rel(0x80B3_8AF8usize));
    let global_23 = read_u32(platform::rel(0x80B3_8AFCusize));
    let global_24 = read_u32(platform::rel(0x80B3_8B00usize));
    let global_25 = read_u32(platform::rel(0x80B3_8B04usize));
    let global_26 = read_u32(platform::rel(0x80B3_8B08usize));
    let global_27 = read_u32(platform::rel(0x80B3_8B0Cusize));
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
    method_call(platform::rel(0x80B6_F758u32), platform::rel(0x80B3_8B78u32), platform::rel(0x80B3_8B04u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F758usize), platform::rel(0x80B3_8BC4u32));
    write_u32(platform::rel(0x80B6_F764usize), local_44);
    write_u32(platform::rel(0x80B6_F768usize), local_48);
    write_u32(platform::rel(0x80B6_F76Cusize), local_4c);
    write_u32(platform::rel(0x80B6_F770usize), local_38);
    write_u32(platform::rel(0x80B6_F774usize), local_3c);
    write_u32(platform::rel(0x80B6_F778usize), local_40);
    write_u32(platform::rel(0x80B6_F77Cusize), local_2c);
    write_u32(platform::rel(0x80B6_F780usize), local_30);
    write_u32(platform::rel(0x80B6_F784usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F758u32), platform::rel(0x80A1_F390u32), platform::rel(0x80B6_F748u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B3_8B10usize));
    let global_29 = read_u32(platform::rel(0x80B3_8B14usize));
    let global_30 = read_u32(platform::rel(0x80B3_8B18usize));
    let global_31 = read_u32(platform::rel(0x80B3_8B1Cusize));
    let global_32 = read_u32(platform::rel(0x80B3_8B20usize));
    let global_33 = read_u32(platform::rel(0x80B3_8B24usize));
    let global_34 = read_u32(platform::rel(0x80B3_8B28usize));
    let global_35 = read_u32(platform::rel(0x80B3_8B2Cusize));
    let global_36 = read_u32(platform::rel(0x80B3_8B30usize));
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
    method_call(platform::rel(0x80B6_F798u32), platform::rel(0x80B3_8BA0u32), platform::rel(0x80B3_8B28u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F798usize), platform::rel(0x80B3_8BC4u32));
    write_u32(platform::rel(0x80B6_F7A4usize), local_20);
    write_u32(platform::rel(0x80B6_F7A8usize), local_24);
    write_u32(platform::rel(0x80B6_F7ACusize), local_28);
    write_u32(platform::rel(0x80B6_F7B0usize), local_14);
    write_u32(platform::rel(0x80B6_F7B4usize), local_18);
    write_u32(platform::rel(0x80B6_F7B8usize), local_1c);
    write_u32(platform::rel(0x80B6_F7BCusize), global_28);
    write_u32(platform::rel(0x80B6_F7C0usize), local_c);
    write_u32(platform::rel(0x80B6_F7C4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B6_F798u32), platform::rel(0x80A1_F390u32), platform::rel(0x80B6_F788u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1F3F0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a1f3f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A1F480` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a1f480(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1F5B0` (`d_enemiesNP`), 432 bytes.
pub unsafe fn step_through_800d0520_80a1f5b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_B6FCusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let field_b4_2 = read_f32(this + 0xB4);
    write_u32(this + 0x7A4, 0);
    write_u32(this + 0x7A8, 0);
    write_f32(this + 0x788, field_ac);
    write_f32(this + 0x78C, field_b0);
    write_f32(this + 0x790, field_b4);
    write_f32(this + 0x7A0, field_b4_2);
    write_f32(this + 0x618, global);
    write_f32(this + 0x61C, global);
    write_f32(this + 0x620, global);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_2 = read_u32(0x8042_9FC8);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let method_call = platform::guest_fn!(0x800D_0520, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(global_2, (this + 0x788) as u32, field_120e, field_b4_2, field_b4, field_b0, field_ac);
    let chosen: u32;
    if result == 1 {
        chosen = 2;
    } else {
        let chosen_2: u32;
        if result.wrapping_sub(3) <= 2 {
            chosen_2 = 2;
        } else {
            call1(platform::rel(0x80A1_F950usize), this as u32);
            let global_3 = read_f32(platform::rel(0x80B2_B700usize));
            let global_4 = read_f32(platform::rel(0x80B2_B704usize));
            let global_5 = read_f32(platform::rel(0x80B2_B6FCusize));
            write_f32(this + 0xDC, global_3);
            let field_b0_2 = read_f32(this + 0xB0);
            write_f32(this + 0xE0, global_3);
            write_f32(this + 0xE4, global_3);
            write_f32(this + 0xD0, global_5);
            write_f32(this + 0xD4, (f64::from(global_4) * f64::from(global_3)) as f32);
            let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32, f32, f32) -> u32);
            method_call(this as u32, field_b0_2, global_5, global_3);
            let global_6 = read_f32(platform::rel(0x80B2_B708usize));
            let global_7 = read_f32(platform::rel(0x80B2_B70Cusize));
            let global_8 = read_f32(platform::rel(0x80B2_B710usize));
            let global_9 = read_f32(platform::rel(0x80B2_B714usize));
            let global_10 = read_f32(platform::rel(0x80B2_B6FCusize));
            write_f32(this + 0x77C, global_6);
            let field_38f = u32::from(read_u8(this + 0x38F));
            write_f32(this + 0x780, global_6);
            write_f32(this + 0x784, global_6);
            write_f32(this + 0x760, global_7);
            write_f32(this + 0x764, global_8);
            write_f32(this + 0x768, global_9);
            write_f32(this + 0x76C, global_10);
            write_u32(this + 0x770, 0x8002_0BF0);
            write_u32(this + 0x774, 0x8002_0E70);
            write_u32(this + 0x778, 0x8002_1010);
            let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x534) as u32, this as u32, (this + 0x760) as u32, 3, field_38f, (this + 0x77C) as u32, 0x8002_1010, 0x8002_0E70, global_9, global_8, global_7, global_6);
            write_u32(this + 0x604, 0x261);
            write_u32(this + 0x580, 0x8002_1180);
            write_u32(this + 0x584, 0x8002_1170);
            write_u32(this + 0x588, 0x8002_11A0);
            call4(0x8007_F900, (this + 0x534) as u32, 0x8002_11A0, 0x8002_1170, 0x8002_1180);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            call2(method, this as u32, platform::rel(0x80B6_F7D8u32));
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1F810` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_801c0bd0_80a1f810(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B714usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x1C, field_b4);
    write_f32(stack + 0x18, fadds(f64::from(field_b0), f64::from(global)));
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x730) as u32, field_102, field_100, field_ac, fadds(f64::from(field_b0), f64::from(global)), field_b4);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x730) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x730) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x730) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x6B8) as u32, (this + 0x730) as u32);
    call2(0x8016_A150, (this + 0x6B8) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x6B8) as u32, 0);
    call3(0x8016_8180, (this + 0x6B8) as u32, 0, (stack + 0x20) as u32);
    let local_54 = read_f32(stack + 0x4C);
    let local_44 = read_f32(stack + 0x3C);
    let local_34 = read_f32(stack + 0x2C);
    write_f32(this + 0x794, local_34);
    write_f32(this + 0x798, local_44);
    write_f32(this + 0x79C, local_54);
    let object_6b8 = read_u32(this + 0x6B8) as usize;
    let method = read_u32(object_6b8 + 0x14) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
    method_call((this + 0x6B8) as u32, local_44, local_54);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A1F920` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80a1f920(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x534));
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A1FC80` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a1fc80(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_F818u32));
    result
}

/// Calls `0x80A1FC80`.
///
/// # Original (untabled)
/// - Address: `0x80A1FCA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a1fc80_80a1fca0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A1_FC80usize), arg3);
    result
}

/// Calls `0x80A1FC80`.
///
/// # Original (untabled)
/// - Address: `0x80A1FCB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a1fc80_80a1fcb0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A1_FC80usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1FCC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1fcc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1FCD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1fcd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1FD20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1fd20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1FD30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1fd30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A1FD40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a1fd40() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1FD50` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80168d80_80a1fd50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x6F8) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x6F8), 0);
        }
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A1FDF0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a1fdf0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_8F48usize));
    let global_2 = read_u32(platform::rel(0x80B3_8F4Cusize));
    let global_3 = read_u32(platform::rel(0x80B3_8F50usize));
    let global_4 = read_u32(platform::rel(0x80B3_8F54usize));
    let global_5 = read_u32(platform::rel(0x80B3_8F58usize));
    let global_6 = read_u32(platform::rel(0x80B3_8F5Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_8F60usize));
    let global_8 = read_u32(platform::rel(0x80B3_8F64usize));
    let global_9 = read_u32(platform::rel(0x80B3_8F68usize));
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
    method_call(platform::rel(0x80B6_F7D8u32), platform::rel(0x80B3_8F90u32), platform::rel(0x80B3_8F60u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F7D8usize), platform::rel(0x80B3_8FD4u32));
    write_u32(platform::rel(0x80B6_F7E4usize), local_44);
    write_u32(platform::rel(0x80B6_F7E8usize), local_48);
    write_u32(platform::rel(0x80B6_F7ECusize), local_4c);
    write_u32(platform::rel(0x80B6_F7F0usize), local_38);
    write_u32(platform::rel(0x80B6_F7F4usize), local_3c);
    write_u32(platform::rel(0x80B6_F7F8usize), local_40);
    write_u32(platform::rel(0x80B6_F7FCusize), local_2c);
    write_u32(platform::rel(0x80B6_F800usize), local_30);
    write_u32(platform::rel(0x80B6_F804usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F7D8u32), platform::rel(0x80A1_FFB0u32), platform::rel(0x80B6_F7C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_8F6Cusize));
    let global_11 = read_u32(platform::rel(0x80B3_8F70usize));
    let global_12 = read_u32(platform::rel(0x80B3_8F74usize));
    let global_13 = read_u32(platform::rel(0x80B3_8F78usize));
    let global_14 = read_u32(platform::rel(0x80B3_8F7Cusize));
    let global_15 = read_u32(platform::rel(0x80B3_8F80usize));
    let global_16 = read_u32(platform::rel(0x80B3_8F84usize));
    let global_17 = read_u32(platform::rel(0x80B3_8F88usize));
    let global_18 = read_u32(platform::rel(0x80B3_8F8Cusize));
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
    method_call(platform::rel(0x80B6_F818u32), platform::rel(0x80B3_8FB0u32), platform::rel(0x80B3_8F84u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F818usize), platform::rel(0x80B3_8FD4u32));
    write_u32(platform::rel(0x80B6_F824usize), local_20);
    write_u32(platform::rel(0x80B6_F828usize), local_24);
    write_u32(platform::rel(0x80B6_F82Cusize), local_28);
    write_u32(platform::rel(0x80B6_F830usize), local_14);
    write_u32(platform::rel(0x80B6_F834usize), local_18);
    write_u32(platform::rel(0x80B6_F838usize), local_1c);
    write_u32(platform::rel(0x80B6_F83Cusize), global_10);
    write_u32(platform::rel(0x80B6_F840usize), local_c);
    write_u32(platform::rel(0x80B6_F844usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_F818u32), platform::rel(0x80A1_FFB0u32), platform::rel(0x80B6_F808u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A20010` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a20010(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A200A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a200a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A201B0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn create_80a201b0() -> u32 {
    let result = call1(0x8016_28C0, 0x708);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_9054u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_9054u32));
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        write_u32(result.wrapping_add(0x6C0) as usize, 0);
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A20650` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8007fda0_80a20650(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_6f0 = read_f32(this + 0x6F0);
    let field_61c = read_f32(this + 0x61C);
    write_f32(this + 0xB0, fadds(f64::from(field_6f0), f64::from(field_61c)));
    let method_call = platform::guest_fn!(0x8007_FDA0, fn(u32, f32) -> u32);
    method_call((this + 0x534) as u32, field_6f0);
    call1(0x8002_17B0, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x80B2_B758usize));
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x80B2_B75Cusize));
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x698) as u32, fsubs(f64::from(field_ac), f64::from(global_2)), -(fadds(f64::from(global), f64::from(field_b0))), field_b4);
    let field_dc = read_f32(this + 0xDC);
    let method_call = platform::guest_fn!(0x8001_46D0, fn(u32, f32) -> u32);
    method_call((this + 0x698) as u32, field_dc);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A20700` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a20700() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A20710` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a20710(this: usize) -> u32 {
    let field_6bc = read_u32(this + 0x6BC);
    if field_6bc != 0 {
        let result = call2(0x8007_8520, field_6bc, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A20E50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a20e50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A20E60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a20e60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A20EC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a20ec0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A20ED0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a20ed0() {
}

/// Calls `0x80A20BD0`.
///
/// # Original (untabled)
/// - Address: `0x80A20EE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a20bd0_80a20ee0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_0BD0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A20EF0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_80161800_80a20ef0(this: usize, arg4: u32) {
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A20FA0` (`d_enemiesNP`), 540 bytes.
pub unsafe fn step_through_80a00160_80a20fa0() -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B76Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_B770usize));
    let global_3 = read_f32(platform::rel(0x80B2_B774usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x80B3_9024usize), global_4);
    write_f32(stack + 0x48, global);
    write_f32(stack + 0x4C, global_2);
    write_f32(stack + 0x50, global_3);
    write_f32(platform::rel(0x80B3_9030usize), global);
    write_f32(platform::rel(0x80B3_9034usize), global_2);
    write_f32(platform::rel(0x80B3_9038usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x80A2_11C0u32), platform::rel(0x80B6_F848u32), platform::rel(0x80B3_9018u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    let global_6 = read_u32(platform::rel(0x80B3_9340usize));
    let global_7 = read_u32(platform::rel(0x80B3_9344usize));
    let global_8 = read_u32(platform::rel(0x80B3_9348usize));
    let global_9 = read_u32(platform::rel(0x80B3_934Cusize));
    let global_10 = read_u32(platform::rel(0x80B3_9350usize));
    let global_11 = read_u32(platform::rel(0x80B3_9354usize));
    let global_12 = read_u32(platform::rel(0x80B3_9358usize));
    let global_13 = read_u32(platform::rel(0x80B3_935Cusize));
    let global_14 = read_u32(platform::rel(0x80B3_9360usize));
    write_u32(platform::rel(0x80B6_F854usize), global_5);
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
    method_call(platform::rel(0x80B6_F868u32), platform::rel(0x80B3_9388u32), platform::rel(0x80B3_9358u32), global_13, global_12, global_11, global_10, global_9);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F868usize), platform::rel(0x80B3_93DCu32));
    write_u32(platform::rel(0x80B6_F874usize), local_44);
    write_u32(platform::rel(0x80B6_F878usize), local_48);
    write_u32(platform::rel(0x80B6_F87Cusize), local_4c);
    write_u32(platform::rel(0x80B6_F880usize), local_38);
    write_u32(platform::rel(0x80B6_F884usize), local_3c);
    write_u32(platform::rel(0x80B6_F888usize), local_40);
    write_u32(platform::rel(0x80B6_F88Cusize), local_2c);
    write_u32(platform::rel(0x80B6_F890usize), local_30);
    write_u32(platform::rel(0x80B6_F894usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F868u32), platform::rel(0x80A2_1220u32), platform::rel(0x80B6_F858u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_15 = read_u32(platform::rel(0x80B3_9364usize));
    let global_16 = read_u32(platform::rel(0x80B3_9368usize));
    let global_17 = read_u32(platform::rel(0x80B3_936Cusize));
    let global_18 = read_u32(platform::rel(0x80B3_9370usize));
    let global_19 = read_u32(platform::rel(0x80B3_9374usize));
    let global_20 = read_u32(platform::rel(0x80B3_9378usize));
    let global_21 = read_u32(platform::rel(0x80B3_937Cusize));
    let global_22 = read_u32(platform::rel(0x80B3_9380usize));
    let global_23 = read_u32(platform::rel(0x80B3_9384usize));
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
    method_call(platform::rel(0x80B6_F8A8u32), platform::rel(0x80B3_93B0u32), platform::rel(0x80B3_937Cu32), global_22, global_21, global_20, global_19, global_18);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F8A8usize), platform::rel(0x80B3_93DCu32));
    write_u32(platform::rel(0x80B6_F8B4usize), local_20);
    write_u32(platform::rel(0x80B6_F8B8usize), local_24);
    write_u32(platform::rel(0x80B6_F8BCusize), local_28);
    write_u32(platform::rel(0x80B6_F8C0usize), local_14);
    write_u32(platform::rel(0x80B6_F8C4usize), local_18);
    write_u32(platform::rel(0x80B6_F8C8usize), local_1c);
    write_u32(platform::rel(0x80B6_F8CCusize), global_15);
    write_u32(platform::rel(0x80B6_F8D0usize), local_c);
    write_u32(platform::rel(0x80B6_F8D4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B6_F8A8u32), platform::rel(0x80A2_1220u32), platform::rel(0x80B6_F898u32), local_c, global_15, local_1c, local_18, local_14);
    result_5
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80A211C0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80a211c0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80B3_9018u32), platform::rel(0x80A2_11E0u32), 0x24, 1);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A211E0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a211e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A21280` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a21280(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A21310` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a21310(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A215D0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_80a21a30_80a215d0(this: usize) -> u32 {
    call1(platform::rel(0x80A2_1A30usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A2_1960usize), this as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(platform::rel(0x80A2_16A0usize), this as u32);
    call1(0x8002_17B0, this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A21DD0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_80166a70_80a21dd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x734), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x6F8) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x6F8), 0);
        }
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A21E80` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a21e80() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_9780usize));
    let global_2 = read_u32(platform::rel(0x80B3_978Cusize));
    let global_3 = read_u32(platform::rel(0x80B3_9784usize));
    let global_4 = read_u32(platform::rel(0x80B3_9788usize));
    let global_5 = read_u32(platform::rel(0x80B3_9790usize));
    let global_6 = read_u32(platform::rel(0x80B3_9794usize));
    let global_7 = read_u32(platform::rel(0x80B3_9798usize));
    let global_8 = read_u32(platform::rel(0x80B3_979Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_97A0usize));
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
    method_call(platform::rel(0x80B6_F8E8u32), platform::rel(0x80B3_97A4u32), platform::rel(0x80B3_9798u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F8E8usize), platform::rel(0x80B3_97C8u32));
    write_u32(platform::rel(0x80B6_F8F4usize), local_20);
    write_u32(platform::rel(0x80B6_F8F8usize), local_24);
    write_u32(platform::rel(0x80B6_F8FCusize), local_28);
    write_u32(platform::rel(0x80B6_F900usize), local_14);
    write_u32(platform::rel(0x80B6_F904usize), local_18);
    write_u32(platform::rel(0x80B6_F908usize), local_1c);
    write_u32(platform::rel(0x80B6_F90Cusize), local_8);
    write_u32(platform::rel(0x80B6_F910usize), local_c);
    write_u32(platform::rel(0x80B6_F914usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B6_F8E8u32), platform::rel(0x80A2_1F90u32), platform::rel(0x80B6_F8D8u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A21FF0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a21ff0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A22080` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a22080(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A22570` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80a22570(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x534));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A22EE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a22ee0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A22EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a22ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A22F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a22f00() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A22F10` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80166a70_80a22f10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x76C), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x740), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x6FC), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x6BC), 0xFFFF_FFFF);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A22FC0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a22fc0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_9CA0usize));
    let global_2 = read_u32(platform::rel(0x80B3_9CA4usize));
    let global_3 = read_u32(platform::rel(0x80B3_9CA8usize));
    let global_4 = read_u32(platform::rel(0x80B3_9CACusize));
    let global_5 = read_u32(platform::rel(0x80B3_9CB0usize));
    let global_6 = read_u32(platform::rel(0x80B3_9CB4usize));
    let global_7 = read_u32(platform::rel(0x80B3_9CB8usize));
    let global_8 = read_u32(platform::rel(0x80B3_9CBCusize));
    let global_9 = read_u32(platform::rel(0x80B3_9CC0usize));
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
    method_call(platform::rel(0x80B6_F928u32), platform::rel(0x80B3_9CE8u32), platform::rel(0x80B3_9CB8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F928usize), platform::rel(0x80B3_9D34u32));
    write_u32(platform::rel(0x80B6_F934usize), local_44);
    write_u32(platform::rel(0x80B6_F938usize), local_48);
    write_u32(platform::rel(0x80B6_F93Cusize), local_4c);
    write_u32(platform::rel(0x80B6_F940usize), local_38);
    write_u32(platform::rel(0x80B6_F944usize), local_3c);
    write_u32(platform::rel(0x80B6_F948usize), local_40);
    write_u32(platform::rel(0x80B6_F94Cusize), local_2c);
    write_u32(platform::rel(0x80B6_F950usize), local_30);
    write_u32(platform::rel(0x80B6_F954usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F928u32), platform::rel(0x80A2_3180u32), platform::rel(0x80B6_F918u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_9CC4usize));
    let global_11 = read_u32(platform::rel(0x80B3_9CC8usize));
    let global_12 = read_u32(platform::rel(0x80B3_9CCCusize));
    let global_13 = read_u32(platform::rel(0x80B3_9CD0usize));
    let global_14 = read_u32(platform::rel(0x80B3_9CD4usize));
    let global_15 = read_u32(platform::rel(0x80B3_9CD8usize));
    let global_16 = read_u32(platform::rel(0x80B3_9CDCusize));
    let global_17 = read_u32(platform::rel(0x80B3_9CE0usize));
    let global_18 = read_u32(platform::rel(0x80B3_9CE4usize));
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
    method_call(platform::rel(0x80B6_F968u32), platform::rel(0x80B3_9D0Cu32), platform::rel(0x80B3_9CDCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F968usize), platform::rel(0x80B3_9D34u32));
    write_u32(platform::rel(0x80B6_F974usize), local_20);
    write_u32(platform::rel(0x80B6_F978usize), local_24);
    write_u32(platform::rel(0x80B6_F97Cusize), local_28);
    write_u32(platform::rel(0x80B6_F980usize), local_14);
    write_u32(platform::rel(0x80B6_F984usize), local_18);
    write_u32(platform::rel(0x80B6_F988usize), local_1c);
    write_u32(platform::rel(0x80B6_F98Cusize), global_10);
    write_u32(platform::rel(0x80B6_F990usize), local_c);
    write_u32(platform::rel(0x80B6_F994usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_F968u32), platform::rel(0x80A2_3180u32), platform::rel(0x80B6_F958u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A231E0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a231e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A23270` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a23270(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A23380` (`d_enemiesNP`), 116 bytes.
pub unsafe fn create_80a23380() -> u32 {
    let result = call1(0x8016_28C0, 0x700);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_9D9Cu32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_9D9Cu32));
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        write_u32(result.wrapping_add(0x6C0) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A23400` (`d_enemiesNP`), 116 bytes.
pub unsafe fn create_80a23400() -> u32 {
    let result = call1(0x8016_28C0, 0x700);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_9D9Cu32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_9D9Cu32));
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        write_u32(result.wrapping_add(0x6C0) as usize, 0);
    }
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A23480` (`d_enemiesNP`), 704 bytes.
pub unsafe fn step_through_80021690_80a23480(this: usize) -> u32 {
    let field_8 = u32::from(read_u16(this + 8));
    write_u32(this + 0x6F8, 0);
    if field_8 == 0x4E {
        write_u32(this + 0x6F8, 1);
    } else {
        if field_8 == 0x4F {
            write_u32(this + 0x6F8, 2);
        }
    }
    let global = read_f32(platform::rel(0x80B2_B7DCusize));
    let global_2 = read_f32(platform::rel(0x80B2_B7D8usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB4, global_2);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0x6EC, field_ac);
    write_f32(this + 0x6F0, field_b0);
    write_f32(this + 0x6F4, global_2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_8, field_b0_2, field_b0, field_ac, global_2);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_3 = read_u32(0x8042_9FC8);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let result_2 = call3(0x800D_0520, global_3, (this + 0x6EC) as u32, field_120e);
    if result_2 == 1 {
        write_u32(this + 0x6F8, 3);
    }
    let pointer_2 = read_u32(0x8042_A1C8) as usize;
    let global_4 = read_u32(0x8042_9F30);
    let field_120e_2 = u32::from(read_u8(pointer_2 + 0x120E));
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_3 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x800B_0FD0, fn(u32, u32, f32, f32) -> u32);
    let result_3 = method_call(global_4, field_120e_2, field_ac_2, field_b0_3);
    if result_3 & 0xFFFF != 0 {
        write_u32(this + 0x6F8, 3);
    }
    let field_6f8 = read_u32(this + 0x6F8);
    let global_5 = read_f32(platform::rel(0x80B2_B7DCusize));
    let global_6 = read_f32(platform::rel(0x80B2_B7E0usize));
    let global_7 = read_f32(platform::rel(0x80B2_B7E4usize));
    let global_8 = read_f32(platform::rel(0x80B2_B7E8usize));
    let global_9 = read_f32(platform::rel(0x80B2_B7ECusize));
    write_f32(this + 0x6E0, global_5);
    write_f32(this + 0x6E4, global_5);
    write_f32(this + 0x6E8, global_5);
    write_f32(this + 0x6C4, global_6);
    write_f32(this + 0x6C8, global_7);
    write_f32(this + 0x6CC, global_8);
    write_f32(this + 0x6D0, global_9);
    if field_6f8 == 3 {
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x6DC, 0);
    } else {
        write_u32(this + 0x6D4, 0x8002_0BF0);
        write_u32(this + 0x6D8, 0x8002_0E70);
        write_u32(this + 0x6DC, 0x8002_1010);
    }
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x6C4) as u32, 3, field_38f, (this + 0x6E0) as u32, global_8, global_7, global_6, global_5);
    let field_6f8_2 = read_u32(this + 0x6F8);
    let chosen: u32;
    if field_6f8_2 == 3 {
        chosen = 0x60;
    } else {
        chosen = 0x260;
    }
    write_u32(this + 0x604, chosen);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call4(0x8007_F900, (this + 0x534) as u32, 0x8002_11A0, 0x8002_1170, chosen);
    let field_6bc = read_u32(this + 0x6BC);
    let global_10 = read_u32(0x8042_9DD0);
    if global_10 != field_6bc {
        if field_6bc != 0 {
            let chosen_2: u32;
            if field_6bc.wrapping_add(0x64) != 0 {
                chosen_2 = field_6bc;
            } else {
                chosen_2 = field_6bc.wrapping_add(0x64);
            }
            call3(0x8016_1800, field_6bc.wrapping_add(0x64), (this + 0x6BC) as u32, chosen_2);
        }
        if global_10 != 0 {
            let chosen_3: u32;
            if global_10.wrapping_add(0x64) != 0 {
                chosen_3 = global_10;
            } else {
                chosen_3 = global_10.wrapping_add(0x64);
            }
            call3(0x8016_1750, global_10.wrapping_add(0x64), (this + 0x6BC) as u32, chosen_3);
        }
    }
    let field_6bc_2 = read_u32(this + 0x6BC);
    let result_8 = call2(0x8007_8520, field_6bc_2, 0);
    call2(0x8001_4820, result_8, (this + 0x698) as u32);
    let global_11 = read_f32(platform::rel(0x80B2_B7E4usize));
    let field_b0_4 = read_f32(this + 0xB0);
    let field_6f8_3 = read_u32(this + 0x6F8);
    let field_ac_3 = read_f32(this + 0xAC);
    let global_12 = read_f32(platform::rel(0x80B2_B7E8usize));
    write_f32(this + 0x6A4, fsubs(f64::from(field_ac_3), f64::from(global_12)));
    write_f32(this + 0x6A8, -(fadds(f64::from(global_11), f64::from(field_b0_4))));
    if field_6f8_3 == 3 {
        write_u16(this + 0x6A0, 0x32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_F9E8u32), fsubs(f64::from(field_ac_3), f64::from(global_12)), field_ac_3);
    } else {
        write_u16(this + 0x6A0, 0x30);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_F9A8u32), fsubs(f64::from(field_ac_3), f64::from(global_12)), field_ac_3);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A23C20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a23c20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A23C30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a23c30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A23C40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a23c40() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A23C50` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_80161800_80a23c50(this: usize, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A23D00` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a23d00() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_A088usize));
    let global_2 = read_u32(platform::rel(0x80B3_A08Cusize));
    let global_3 = read_u32(platform::rel(0x80B3_A090usize));
    let global_4 = read_u32(platform::rel(0x80B3_A094usize));
    let global_5 = read_u32(platform::rel(0x80B3_A098usize));
    let global_6 = read_u32(platform::rel(0x80B3_A09Cusize));
    let global_7 = read_u32(platform::rel(0x80B3_A0A0usize));
    let global_8 = read_u32(platform::rel(0x80B3_A0A4usize));
    let global_9 = read_u32(platform::rel(0x80B3_A0A8usize));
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
    method_call(platform::rel(0x80B6_F9A8u32), platform::rel(0x80B3_A0D0u32), platform::rel(0x80B3_A0A0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_F9A8usize), platform::rel(0x80B3_A114u32));
    write_u32(platform::rel(0x80B6_F9B4usize), local_44);
    write_u32(platform::rel(0x80B6_F9B8usize), local_48);
    write_u32(platform::rel(0x80B6_F9BCusize), local_4c);
    write_u32(platform::rel(0x80B6_F9C0usize), local_38);
    write_u32(platform::rel(0x80B6_F9C4usize), local_3c);
    write_u32(platform::rel(0x80B6_F9C8usize), local_40);
    write_u32(platform::rel(0x80B6_F9CCusize), local_2c);
    write_u32(platform::rel(0x80B6_F9D0usize), local_30);
    write_u32(platform::rel(0x80B6_F9D4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_F9A8u32), platform::rel(0x80A2_3EC0u32), platform::rel(0x80B6_F998u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_A0ACusize));
    let global_11 = read_u32(platform::rel(0x80B3_A0B0usize));
    let global_12 = read_u32(platform::rel(0x80B3_A0B4usize));
    let global_13 = read_u32(platform::rel(0x80B3_A0B8usize));
    let global_14 = read_u32(platform::rel(0x80B3_A0BCusize));
    let global_15 = read_u32(platform::rel(0x80B3_A0C0usize));
    let global_16 = read_u32(platform::rel(0x80B3_A0C4usize));
    let global_17 = read_u32(platform::rel(0x80B3_A0C8usize));
    let global_18 = read_u32(platform::rel(0x80B3_A0CCusize));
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
    method_call(platform::rel(0x80B6_F9E8u32), platform::rel(0x80B3_A0F0u32), platform::rel(0x80B3_A0C4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_F9E8usize), platform::rel(0x80B3_A114u32));
    write_u32(platform::rel(0x80B6_F9F4usize), local_20);
    write_u32(platform::rel(0x80B6_F9F8usize), local_24);
    write_u32(platform::rel(0x80B6_F9FCusize), local_28);
    write_u32(platform::rel(0x80B6_FA00usize), local_14);
    write_u32(platform::rel(0x80B6_FA04usize), local_18);
    write_u32(platform::rel(0x80B6_FA08usize), local_1c);
    write_u32(platform::rel(0x80B6_FA0Cusize), global_10);
    write_u32(platform::rel(0x80B6_FA10usize), local_c);
    write_u32(platform::rel(0x80B6_FA14usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_F9E8u32), platform::rel(0x80A2_3EC0u32), platform::rel(0x80B6_F9D8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A23F20` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a23f20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A23FB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a23fb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A240C0` (`d_enemiesNP`), 676 bytes.
pub unsafe fn step_through_800d0520_80a240c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_B818usize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(this + 0x704, 0);
    write_u32(this + 0x708, 0);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x6EC, field_ac);
    write_f32(this + 0x6F0, field_b0);
    write_f32(this + 0x6F4, global);
    write_f32(this + 0x700, global);
    write_u32(this + 0x70C, field_4 & 0xF);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_2 = read_u32(0x8042_9FC8);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let method_call = platform::guest_fn!(0x800D_0520, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(global_2, (this + 0x6EC) as u32, field_120e, 0x8043_0000, 0, field_ac, global);
    if result == 1 {
        write_u32(this + 0x704, 3);
    } else {
        if result == 2 {
            write_u32(this + 0x70C, 1);
        } else {
            if result.wrapping_sub(3) <= 2 {
                return 2;
            }
        }
    }
    let global_3 = read_f32(platform::rel(0x80B2_B81Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_B820usize));
    let global_5 = read_f32(platform::rel(0x80B2_B824usize));
    write_f32(this + 0xDC, global_3);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_f32(this + 0xD0, global_4);
    write_f32(this + 0xD4, global_5);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b0_2, global_4, global_3);
    let field_704 = read_u32(this + 0x704);
    let global_6 = read_f32(platform::rel(0x80B2_B81Cusize));
    let global_7 = read_f32(platform::rel(0x80B2_B828usize));
    let global_8 = read_f32(platform::rel(0x80B2_B82Cusize));
    let global_9 = read_f32(platform::rel(0x80B2_B830usize));
    let global_10 = read_f32(platform::rel(0x80B2_B824usize));
    let global_11 = read_f32(platform::rel(0x80B2_B834usize));
    write_f32(this + 0x638, global_6);
    write_f32(this + 0x640, global_7);
    write_f32(this + 0x6E0, global_6);
    write_f32(this + 0x6E4, global_6);
    write_f32(this + 0x6E8, global_6);
    write_f32(this + 0x6C4, global_8);
    write_f32(this + 0x6C8, global_9);
    write_f32(this + 0x6CC, global_10);
    write_f32(this + 0x6D0, global_11);
    let chosen: u32;
    if field_704 == 3 {
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x6DC, 0x8002_1100);
        chosen = 0x60;
    } else {
        write_u32(this + 0x6D4, 0x8002_0BF0);
        write_u32(this + 0x6D8, 0x8002_0E70);
        write_u32(this + 0x6DC, 0x8002_1010);
        chosen = 0x260;
    }
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x6C4) as u32, 3, field_38f, (this + 0x6E0) as u32, global_10, global_9, global_8, global_7, global_6);
    write_u32(this + 0x604, chosen | 0x11);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call4(0x8007_F900, (this + 0x534) as u32, 0x8002_11A0, 0x8002_1170, 0x8002_1180);
    let field_6bc = read_u32(this + 0x6BC);
    let global_12 = read_u32(0x8042_9DD0);
    if global_12 != field_6bc {
        if field_6bc != 0 {
            let chosen_2: u32;
            if field_6bc.wrapping_add(0x64) != 0 {
                chosen_2 = field_6bc;
            } else {
                chosen_2 = field_6bc.wrapping_add(0x64);
            }
            call3(0x8016_1800, field_6bc.wrapping_add(0x64), (this + 0x6BC) as u32, chosen_2);
        }
        if global_12 != 0 {
            let chosen_3: u32;
            if global_12.wrapping_add(0x64) != 0 {
                chosen_3 = global_12;
            } else {
                chosen_3 = global_12.wrapping_add(0x64);
            }
            call3(0x8016_1750, global_12.wrapping_add(0x64), (this + 0x6BC) as u32, chosen_3);
        }
    }
    let field_6bc_2 = read_u32(this + 0x6BC);
    let result_7 = call2(0x8007_8520, field_6bc_2, 0);
    call2(0x8001_4820, result_7, (this + 0x698) as u32);
    let global_13 = read_f32(platform::rel(0x80B2_B838usize));
    let field_b0_3 = read_f32(this + 0xB0);
    let field_704_2 = read_u32(this + 0x704);
    let field_ac_2 = read_f32(this + 0xAC);
    let global_14 = read_f32(platform::rel(0x80B2_B824usize));
    let field_7f4d47f0 = u32::from(read_u16(((field_704_2 << 1).wrapping_add(platform::rel(0x80B2_B810u32))) as usize));
    let field_b4 = read_f32(this + 0xB4);
    write_u16(this + 0x6A0, field_7f4d47f0 as u16);
    write_f32(this + 0x6A4, fsubs(f64::from(field_ac_2), f64::from(global_14)));
    write_f32(this + 0x6A8, -(fadds(f64::from(global_13), f64::from(field_b0_3))));
    write_f32(this + 0x6AC, field_b4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B6_FA28u32), platform::rel(0x80B2_B810u32), -(fadds(f64::from(global_13), f64::from(field_b0_3))), fsubs(f64::from(field_ac_2), f64::from(global_14)));
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A24370` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_800217b0_80a24370(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x10) as usize;
    call1(method_3, (this + 0x394) as u32);
    call1(0x8002_17B0, this as u32);
    call1(platform::rel(0x80A2_4AD0usize), this as u32);
    call1(platform::rel(0x80A2_4490usize), this as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_2 + 0x28) as usize;
    let result_6 = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result_6 as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_7 = call2(method_2, result_6, platform::rel(0x80B6_FA28u32));
    if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A24420` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a24420() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A24430` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a24430(this: usize) -> u32 {
    let field_6bc = read_u32(this + 0x6BC);
    if field_6bc != 0 {
        let result = call2(0x8007_8520, field_6bc, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A24C30` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a24c30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_FA28u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A24C50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a24c50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A24C60` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80a24c60() {
}

/// Calls `0x80A246A0`.
///
/// # Original (untabled)
/// - Address: `0x80A24C70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a246a0_80a24c70(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_46A0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A24C80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a24c80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A24C90` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80a24c90() {
}

/// Calls `0x80A246A0`.
///
/// # Original (untabled)
/// - Address: `0x80A24CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a246a0_80a24ca0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_46A0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A24CB0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_80161800_80a24cb0(this: usize, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A24D60` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a24d60() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_A440usize));
    let global_2 = read_u32(platform::rel(0x80B3_A444usize));
    let global_3 = read_u32(platform::rel(0x80B3_A448usize));
    let global_4 = read_u32(platform::rel(0x80B3_A44Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_A450usize));
    let global_6 = read_u32(platform::rel(0x80B3_A454usize));
    let global_7 = read_u32(platform::rel(0x80B3_A458usize));
    let global_8 = read_u32(platform::rel(0x80B3_A45Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_A460usize));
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
    method_call(platform::rel(0x80B6_FA28u32), platform::rel(0x80B3_A488u32), platform::rel(0x80B3_A458u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_FA28usize), platform::rel(0x80B3_A4CCu32));
    write_u32(platform::rel(0x80B6_FA34usize), local_44);
    write_u32(platform::rel(0x80B6_FA38usize), local_48);
    write_u32(platform::rel(0x80B6_FA3Cusize), local_4c);
    write_u32(platform::rel(0x80B6_FA40usize), local_38);
    write_u32(platform::rel(0x80B6_FA44usize), local_3c);
    write_u32(platform::rel(0x80B6_FA48usize), local_40);
    write_u32(platform::rel(0x80B6_FA4Cusize), local_2c);
    write_u32(platform::rel(0x80B6_FA50usize), local_30);
    write_u32(platform::rel(0x80B6_FA54usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_FA28u32), platform::rel(0x80A2_4F20u32), platform::rel(0x80B6_FA18u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_A464usize));
    let global_11 = read_u32(platform::rel(0x80B3_A468usize));
    let global_12 = read_u32(platform::rel(0x80B3_A46Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_A470usize));
    let global_14 = read_u32(platform::rel(0x80B3_A474usize));
    let global_15 = read_u32(platform::rel(0x80B3_A478usize));
    let global_16 = read_u32(platform::rel(0x80B3_A47Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_A480usize));
    let global_18 = read_u32(platform::rel(0x80B3_A484usize));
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
    method_call(platform::rel(0x80B6_FA68u32), platform::rel(0x80B3_A4A8u32), platform::rel(0x80B3_A47Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_FA68usize), platform::rel(0x80B3_A4CCu32));
    write_u32(platform::rel(0x80B6_FA74usize), local_20);
    write_u32(platform::rel(0x80B6_FA78usize), local_24);
    write_u32(platform::rel(0x80B6_FA7Cusize), local_28);
    write_u32(platform::rel(0x80B6_FA80usize), local_14);
    write_u32(platform::rel(0x80B6_FA84usize), local_18);
    write_u32(platform::rel(0x80B6_FA88usize), local_1c);
    write_u32(platform::rel(0x80B6_FA8Cusize), global_10);
    write_u32(platform::rel(0x80B6_FA90usize), local_c);
    write_u32(platform::rel(0x80B6_FA94usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_FA68u32), platform::rel(0x80A2_4F20u32), platform::rel(0x80B6_FA58u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A24F80` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a24f80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A25010` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a25010(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A254D0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8007f950_80a254d0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B6_FAA8u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        call1(0x8007_F950, (this + 0x534) as u32);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x534) as u32);
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_B84Cusize));
        let field_ac = read_f32(this + 0xAC);
        let field_b4 = read_f32(this + 0xB4);
        let method_call = platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x698) as u32, fsubs(f64::from(field_ac), f64::from(global)), -(fadds(f64::from(global), f64::from(field_b0))), field_b4);
    } else {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_3 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
    }
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A255A0` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_80064af0_80a255a0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B6_FAE8u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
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
        call2(0x8016_A170, (this + 0x8F0) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x8F0) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x8F0) as u32, 0);
        let object_8f0 = read_u32(this + 0x8F0) as usize;
        let method = read_u32(object_8f0 + 0x14) as usize;
        call1(method, (this + 0x8F0) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A25880` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a25880() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A25890` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a25890() {
}
