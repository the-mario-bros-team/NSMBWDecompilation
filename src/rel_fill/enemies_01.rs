//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A25A10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a25a10() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A25AC0` (`d_enemiesNP`), 300 bytes.
pub unsafe fn step_through_80161800_80a25ac0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x930) as u32) != 0 {
            let field_930 = read_u32(this + 0x930);
            if field_930 != 0 {
                let chosen: u32;
                if field_930.wrapping_add(0x64) != 0 {
                    chosen = field_930;
                } else {
                    chosen = field_930.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_930.wrapping_add(0x64), (this + 0x930) as u32, chosen);
            }
        }
        call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
            if ((this + 0x864) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x864) as u32, 0);
            }
            if ((this + 0x82C) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x82C) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                    call2(0x8009_5130, this as u32, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A25BF0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a25bf0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_AB30usize));
    let global_2 = read_u32(platform::rel(0x80B3_AB34usize));
    let global_3 = read_u32(platform::rel(0x80B3_AB38usize));
    let global_4 = read_u32(platform::rel(0x80B3_AB3Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_AB40usize));
    let global_6 = read_u32(platform::rel(0x80B3_AB44usize));
    let global_7 = read_u32(platform::rel(0x80B3_AB48usize));
    let global_8 = read_u32(platform::rel(0x80B3_AB4Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_AB50usize));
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
    method_call(platform::rel(0x80B6_FAA8u32), platform::rel(0x80B3_AB78u32), platform::rel(0x80B3_AB48u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B6_FAA8usize), platform::rel(0x80B3_ABB8u32));
    write_u32(platform::rel(0x80B6_FAB4usize), local_44);
    write_u32(platform::rel(0x80B6_FAB8usize), local_48);
    write_u32(platform::rel(0x80B6_FABCusize), local_4c);
    write_u32(platform::rel(0x80B6_FAC0usize), local_38);
    write_u32(platform::rel(0x80B6_FAC4usize), local_3c);
    write_u32(platform::rel(0x80B6_FAC8usize), local_40);
    write_u32(platform::rel(0x80B6_FACCusize), local_2c);
    write_u32(platform::rel(0x80B6_FAD0usize), local_30);
    write_u32(platform::rel(0x80B6_FAD4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B6_FAA8u32), platform::rel(0x80A2_5DB0u32), platform::rel(0x80B6_FA98u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_AB54usize));
    let global_11 = read_u32(platform::rel(0x80B3_AB58usize));
    let global_12 = read_u32(platform::rel(0x80B3_AB5Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_AB60usize));
    let global_14 = read_u32(platform::rel(0x80B3_AB64usize));
    let global_15 = read_u32(platform::rel(0x80B3_AB68usize));
    let global_16 = read_u32(platform::rel(0x80B3_AB6Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_AB70usize));
    let global_18 = read_u32(platform::rel(0x80B3_AB74usize));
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
    method_call(platform::rel(0x80B6_FAE8u32), platform::rel(0x80B3_AB98u32), platform::rel(0x80B3_AB6Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B6_FAE8usize), platform::rel(0x80B3_ABB8u32));
    write_u32(platform::rel(0x80B6_FAF4usize), local_20);
    write_u32(platform::rel(0x80B6_FAF8usize), local_24);
    write_u32(platform::rel(0x80B6_FAFCusize), local_28);
    write_u32(platform::rel(0x80B6_FB00usize), local_14);
    write_u32(platform::rel(0x80B6_FB04usize), local_18);
    write_u32(platform::rel(0x80B6_FB08usize), local_1c);
    write_u32(platform::rel(0x80B6_FB0Cusize), global_10);
    write_u32(platform::rel(0x80B6_FB10usize), local_c);
    write_u32(platform::rel(0x80B6_FB14usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_FAE8u32), platform::rel(0x80A2_5DB0u32), platform::rel(0x80B6_FAD8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A25E10` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a25e10(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A25EA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a25ea0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A25F90` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8016a960_80a25f90(arg3: u32) -> u32 {
    let global = read_u32(0x8037_7C48);
    call6(0x8016_A960, arg3.wrapping_add(0x524), 0xFFFF_FFFF, global, 0, 0x20, 0);
    call1(0x8016_A9B0, arg3.wrapping_add(0x524));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A25FF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a25ff0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A26000` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a26000() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A26010` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a26010() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A26020` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80069060_80a26020(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80A26090` (`d_enemiesNP`), 252 bytes.
pub unsafe fn create_80a26090() -> u32 {
    let result = call1(0x8016_28C0, 0x760);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_AEF8u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B3_AEF8u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_8D10, result.wrapping_add(0x588));
        write_u32(result.wrapping_add(0x588) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5CC), platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
        write_u32(result.wrapping_add(0x5EC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x5F0) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x620) as usize, 3);
        call2(0x802D_7AA0, result.wrapping_add(0x638), 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x638) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x74C) as usize, 0);
        write_u32(result.wrapping_add(0x750) as usize, 0);
        write_u8(result.wrapping_add(0x754) as usize, 0);
        write_u8(result.wrapping_add(0x755) as usize, 0);
        write_u32(result.wrapping_add(0x758) as usize, 0);
        write_u32(result.wrapping_add(0x75C) as usize, 0);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A26190` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_80a263c0_80a26190(this: usize) -> u32 {
    call1(platform::rel(0x80A2_63C0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_B938usize));
    let global_3 = read_f32(platform::rel(0x80B2_B944usize));
    let global_4 = read_f32(platform::rel(0x80B2_B948usize));
    let global_5 = read_f32(platform::rel(0x80B2_B940usize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_B888u32), platform::rel(0x80B2_B87Cu32), platform::rel(0x80B2_B898u32), global_3, global_5, global, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x238, field_ac);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_B910u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x36D, 2);
    write_u32(this + 0x4FC, 2);
    if (field_4 >> 28) & 3 != 2 {
        let pointer = read_u32(0x8042_9F10) as usize;
        let field_14c = read_u32(pointer + 0x14C);
        write_u32(pointer + 0x14C, field_14c.wrapping_add(1));
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x298) as usize;
    call1(method, this as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A262A0` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_80096240_80a262a0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if (field_4 >> 28) & 3 == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result = call3(method_2, this as u32, platform::rel(0x80B6_FCA8u32), field_4);
        chosen = result;
    } else {
        let chosen_2: u32;
        if (field_4 >> 28) & 3 == 2 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let result_2 = call3(method_3, this as u32, platform::rel(0x80B6_FE28u32), field_4);
            chosen_2 = result_2;
        } else {
            let chosen_3: u32;
            if (field_4 >> 28) & 3 == 3 {
                let field_7fbd3e5c = read_u16(((field_4.rotate_left(29) & 2).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
                write_u32(this + 0x5F8, (field_4 >> 4) & 3);
                write_u8(this + 0x348, ((field_4 >> 4) & 1) as u8);
                write_u16(this + 0x102, field_7fbd3e5c as u16);
                if (field_4 >> 4) & 3 <= 1 {
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_5 = read_u32(object_60_3 + 0xD4) as usize;
                    let result_3 = call4(method_5, this as u32, platform::rel(0x80B6_FD68u32), (field_4 >> 4) & 1, (field_4 >> 4) & 3);
                    return result_3;
                }
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60_4 + 0xD4) as usize;
                let result_4 = call4(method, this as u32, platform::rel(0x80B6_FDA8u32), (field_4 >> 4) & 1, (field_4 >> 4) & 3);
                chosen_3 = result_4;
            } else {
                let result_5 = call3(0x8009_6240, this as u32, (this + 0xAC) as u32, field_4);
                write_u8(this + 0x348, result_5 as u8);
                let field_7fbd3e5c_2 = read_u16(((result_5.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7fbd3e5c_2 as u16);
                let object_60_5 = read_u32(this + 0x60) as usize;
                let method_4 = read_u32(object_60_5 + 0xD4) as usize;
                let result_6 = call2(method_4, this as u32, platform::rel(0x80B6_FB28u32));
                chosen_3 = result_6;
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
/// - Address: `0x80A26530` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a26530() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A26540` (`d_enemiesNP`), 376 bytes.
pub unsafe fn step_through_8006a4b0_80a26540(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394_2 + 0x28) as usize;
    let result_2 = call1(method_4, (this + 0x394) as u32);
    let vtable = read_u32(result_2 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method_3, result_2, platform::rel(0x80B6_FE28u32));
    if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_5 = read_u32(object_394_3 + 0x28) as usize;
        let result_4 = call1(method_5, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_7 = read_u32(vtable_2 + 0x14) as usize;
        let result_5 = call2(method_7, result_4, 0x8035_8004);
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
            let field_5ec = read_u32(this + 0x5EC);
            if (field_5ec as i32) > 0 {
                let object_5c0 = read_u32(this + 0x5C0) as usize;
                let method = read_u32(object_5c0 + 0x14) as usize;
                call1(method, (this + 0x5C0) as u32);
                let field_0 = read_u32(this);
                let global = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                call5(0x8019_8660, global, 0x1CD, field_0, stack as u32, 0);
            }
            let field_628 = read_u32(this + 0x628);
            if (field_628 as i32) > 0 {
                write_u32(this + 0x628, field_628.wrapping_sub(1));
            }
            let result_9 = call1(0x8006_5110, this as u32);
            if result_9 == 0 {
                let result_10 = call2(0x8009_75F0, this as u32, (this + 0xAC) as u32);
                if result_10 == 0 {
                    call2(0x8006_4F50, this as u32, 0);
                    return 1;
                }
            }
            let object_60 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60 + 0xD4) as usize;
            call2(method_6, this as u32, platform::rel(0x80B6_FCE8u32));
        }
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A266C0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_800954a0_80a266c0(this: usize) -> u32 {
    let result = call1(0x8009_54A0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method_2, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method, result_2, platform::rel(0x80B6_FCE8u32));
        chosen = (((0u32.wrapping_sub(result_3) | result_3) >> 31).leading_zeros()) >> 5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A26960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a26960() {
}

/// Calls the virtual method in slot `+0x290`.
///
/// # Original (untabled)
/// - Address: `0x80A26A30` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_290_80a26a30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x290) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A26A40` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80065080_80a26a40(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B6_FBA4u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        chosen = 0;
    } else {
        let result_3 = call1(0x8006_5080, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A26CA0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_virtual_80a26ca0(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method_2, arg4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    write_u8(this + 0x38D, (field_0 as i8 as u32) as u8);
    write_u32(this + 0x624, field_0 as i8 as u32);
    write_f32(this + 0x604, global);
    write_f32(this + 0x608, global);
    write_f32(this + 0x60C, global);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method, this as u32, platform::rel(0x80B6_FBA4u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A27120` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a27120() {
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A27130` (`d_enemiesNP`), 540 bytes.
pub unsafe fn step_through_800964a0_80a27130(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_58 = read_f32(arg4 + 0x58);
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_9 = read_u32(object_60 + 0x6C) as usize;
    let method_call = platform::guest_fn!(method_9, fn(u32, f32) -> u32);
    let result = method_call(object_4 as u32, field_58);
    let field_0 = u32::from(read_u8(result as usize));
    let result_2 = call4(0x8009_64A0, this as u32, arg4 as u32, arg5 as u32, 0);
    if result_2 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_10 = read_u32(object_394 + 0x28) as usize;
        let result_3 = call1(method_10, (this + 0x394) as u32);
        let vtable = read_u32(result_3 as usize) as usize;
        let method = read_u32(vtable + 0x14) as usize;
        let result_4 = call2(method, result_3, platform::rel(0x80B6_FB68u32));
        let chosen: u32;
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_2 + 0x28) as usize;
            let result_5 = call1(method_2, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_5 as usize) as usize;
            let method_4 = read_u32(vtable_2 + 0x14) as usize;
            let result_6 = call2(method_4, result_5, platform::rel(0x80B6_FBE8u32));
            let chosen_2: u32;
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let object_394_3 = read_u32(this + 0x394) as usize;
                let method_3 = read_u32(object_394_3 + 0x28) as usize;
                let result_7 = call1(method_3, (this + 0x394) as u32);
                let vtable_3 = read_u32(result_7 as usize) as usize;
                let method_5 = read_u32(vtable_3 + 0x14) as usize;
                let result_8 = call2(method_5, result_7, platform::rel(0x80B6_FC28u32));
                if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                    let result_9 = call3(0x8009_5C80, this as u32, arg4 as u32, arg5 as u32);
                    return result_9;
                }
                chosen_2 = result_8;
            } else {
                chosen_2 = result_6;
            }
            chosen = chosen_2;
        } else {
            chosen = result_4;
        }
        if field_0 >= 4 {
            return chosen;
        }
        write_u8(this + 0x348, ((((u32::from(field_58 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
        write_u8(this + 0x38D, field_0 as u8);
        write_u16((((this as u32).wrapping_add(field_0.rotate_left(1) & 0x1FE)).wrapping_add(0x504)) as usize, 0x20);
        write_u8(this + 0x284, field_0 as u8);
        call3(0x8006_CED0, (stack + 8) as u32, this as u32, (this as u32).wrapping_add(field_0.rotate_left(1) & 0x1FE));
        let result_11 = call1(0x8006_9530, field_0);
        let global_2 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (stack + 8) as u32);
        call4(0x8019_7F00, global_2, 0x195, stack as u32, result_11);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_2 + 0xD4) as usize;
        let result_14 = call2(method_6, this as u32, platform::rel(0x80B6_FC28u32));
        return result_14;
    }
    let object_394_4 = read_u32(this + 0x394) as usize;
    let method_7 = read_u32(object_394_4 + 0x28) as usize;
    let result_15 = call1(method_7, (this + 0x394) as u32);
    let vtable_4 = read_u32(result_15 as usize) as usize;
    let method_8 = read_u32(vtable_4 + 0x14) as usize;
    let result_16 = call2(method_8, result_15, platform::rel(0x80B6_FCE8u32));
    let chosen_3: u32;
    if (0u32.wrapping_sub(result_16) | result_16) >> 31 == 0 {
        let result_17 = call2(0x800A_0FB0, this as u32, object_4 as u32);
        chosen_3 = result_17;
    } else {
        chosen_3 = result_16;
    }
    chosen_3
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A27570` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_8006fa40_80a27570(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B6_FCA8u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(((field_348 ^ 1).wrapping_sub(0x7FBD_3E60)) as usize));
        write_u32(stack + 8, 0x4330_0000);
        let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B968usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B968usize) + 4)));
        write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
        let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
        write_f32(stack, fsubs(local_10, global));
        let method_call = platform::guest_fn!(0x8006_FA40, fn(u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x1EC) as u32, stack as u32, platform::rel(0x80B3_0000u32), field_7fbd3e60, global as f32);
    }
    let global_2 = read_f32(platform::rel(0x80B2_B93Cusize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x29C) as usize;
    let result_4 = call1(method, this as u32);
    let field_5ec = read_u32(this + 0x5EC);
    let chosen: u32;
    if (field_5ec as i32) < 0 {
        write_u32(this + 0x5EC, 0xF0);
        let global_3 = read_f32(platform::rel(0x80B2_B93Cusize));
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x5C0) as u32, 0, global_3);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80B6_FB68u32));
        chosen = result_6;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A27690` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_800954d0_80a27690(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B978usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 8, field_ac);
    write_f32(stack + 0xC, field_b0);
    write_f32(stack + 0x10, field_ac);
    write_f32(stack + 0x14, field_b0);
    write_f32(stack + 0x18, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0x10) as u32, field_ac, field_b0);
    let global_2 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_2, 0x17B, stack as u32, 0);
    let field_458 = u32::from(read_u8(this + 0x458));
    let global_3 = read_f32(platform::rel(0x80B2_B97Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_B93Cusize));
    let field_7fbd3e50 = read_f32(((field_458 << 2).wrapping_sub(0x7FBD_3E50)) as usize);
    write_u8(this + 0x348, field_458 as u8);
    write_f32(this + 0xE8, field_7fbd3e50);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x29C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, field_458, global_3, field_7fbd3e50);
    let field_5ec = read_u32(this + 0x5EC);
    let chosen: u32;
    if (field_5ec as i32) < 0 {
        write_u32(this + 0x5EC, 0xF0);
        let global_5 = read_f32(platform::rel(0x80B2_B93Cusize));
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x5C0) as u32, 0, global_5);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_6 = call2(method_2, this as u32, platform::rel(0x80B6_FB68u32));
        chosen = result_6;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A27960` (`d_enemiesNP`), 384 bytes.
pub unsafe fn step_through_8006a4b0_80a27960(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let global_2 = read_f32(platform::rel(0x80B2_B9A0usize));
    let field_7fbd3e60 = u32::from(read_u8((((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u32(stack + 0x18, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B968usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B968usize) + 4)));
    write_u32(stack + 0x1C, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_4 = read_f32(platform::rel(0x80B2_B960usize));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let field_7fbd3e5c = read_u16((((((u32::from(field_e8 >= global)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u8(this + 0x348, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xE8, (f64::from(global_4) * f64::from(fsubs(local_20, global_3))) as f32);
    write_f32(this + 0xF4, global);
    let global_5 = read_u32(0x8042_9D5C);
    let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(stack as u32, (this + 0xAC) as u32, 0x8043_0000, 0x8042_C1A4, (((u32::from(field_e8 >= global)).leading_zeros()).rotate_left(28)) & 0x1FE, (f64::from(global_4) * f64::from(fsubs(local_20, global_3))) as f32, fsubs(local_20, global_3), global_3 as f32, global);
    call4(0x8019_7F00, global_5, 0x17B, stack as u32, 0);
    let field_620 = read_u32(this + 0x620);
    write_u32(this + 0x620, field_620.wrapping_sub(1));
    if (field_620.wrapping_sub(1) as i32) >= 0 {
        call2(0x8006_CED0, (stack + 8) as u32, this as u32);
        let global_6 = read_u32(0x8042_9D40);
        call5(0x8006_6630, global_6, (stack + 8) as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x29C) as usize;
    call1(method, this as u32);
    let field_5ec = read_u32(this + 0x5EC);
    if (field_5ec as i32) < 0 {
        write_u32(this + 0x5EC, 0xF0);
        let global_7 = read_f32(platform::rel(0x80B2_B93Cusize));
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x5C0) as u32, 0, global_7);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B6_FB68u32));
    }
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A27C10` (`d_enemiesNP`), 32 bytes.
pub unsafe fn call_slot_d4_80a27c10(this: usize) -> u32 {
    write_u8(this + 0x38D, 0xFF);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B6_FDE8u32));
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A27C30` (`d_enemiesNP`), 352 bytes.
pub unsafe fn step_through_8006a4b0_80a27c30(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    if field_0 < 4 {
        let field_504 = u32::from(read_u16((((this as u32).wrapping_add(field_0.rotate_left(1) & 0x1FE)).wrapping_add(0x504)) as usize));
        if field_504 == 0 {
            let field_ac = read_f32(this + 0xAC);
            let field_ac_2 = read_f32(object_4 + 0xAC);
            if field_ac >= field_ac_2 {
                write_u8(this + 0x348, 0);
            } else {
                write_u8(this + 0x348, 1);
            }
            write_u8(this + 0x38D, field_0 as u8);
            let global = read_u32(0x8042_9D5C);
            let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32) -> u32);
            method_call(stack as u32, (this + 0xAC) as u32, field_ac);
            call4(0x8019_7F00, global, 0x17B, stack as u32, 0);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_2 + 0x20C) as usize;
            call2(method_4, this as u32, (object_4 + 0xAC) as u32);
            let field_38d = u32::from(read_u8(this + 0x38D));
            write_u16((((this as u32).wrapping_add((field_38d as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
            let field_5ec = read_u32(this + 0x5EC);
            if (field_5ec as i32) < 0 {
                let global_2 = read_f32(platform::rel(0x80B2_B93Cusize));
                write_u32(this + 0x5EC, 0xF0);
                let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                method_call((this + 0x5C0) as u32, 0, global_2);
            }
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_3 + 0x29C) as usize;
            call1(method_2, this as u32);
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_4 + 0xD4) as usize;
            call2(method_3, this as u32, platform::rel(0x80B6_FBE8u32));
        }
    }
    1
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80A28590` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_slot_3f4_80a28590(this: usize, arg4: usize) -> u32 {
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A28750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a28750() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A28830` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80a28830(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    write_f32(this + 0xE8, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A28850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a28850() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A28A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a28a20() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A28C70` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8005f900_80a28c70(this: usize) -> u32 {
    let field_624 = read_u32(this + 0x624);
    let result = call1(0x8005_F900, field_624);
    call2(0x8012_E510, result, this as u32);
    let field_178 = read_u32(this + 0x178);
    let field_614 = read_f32(this + 0x614);
    let field_610 = read_f32(this + 0x610);
    let field_61c = read_f32(this + 0x61C);
    let field_618 = read_f32(this + 0x618);
    write_u32(this + 0x178, field_178 & 0xFFFF_FF7F);
    write_u8(this + 0x175, 0);
    write_f32(this + 0x164, field_610);
    write_f32(this + 0x168, field_614);
    write_f32(this + 0x16C, field_618);
    write_f32(this + 0x170, field_61c);
    let method_call = platform::guest_fn!(0x800D_98F0, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x2DC) as u32, 0, field_614, field_618, field_61c);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_12c = read_u32(this + 0x12C);
    let field_120 = read_u32(this + 0x120);
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u32(this + 0x274, 0);
    write_u32(this + 0x12C, field_12c & 0xFFFF_FFFC);
    write_u32(this + 0x120, field_120 | 2);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    field_120 | 2
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A28D30` (`d_enemiesNP`), 496 bytes.
pub unsafe fn step_through_8005f900_80a28d30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_624 = read_u32(this + 0x624);
    let result = call1(0x8005_F900, field_624);
    let object_548 = read_u32(this + 0x548) as usize;
    let method_4 = read_u32(object_548 + 0x1C) as usize;
    call1(method_4, (this + 0x548) as u32);
    let object_638 = read_u32(this + 0x638) as usize;
    let method = read_u32(object_638 + 0xA0) as usize;
    call6(method, (this + 0x638) as u32, platform::rel(0x80B3_AEC4u32), 0, (this + 0x62C) as u32, 0, 0);
    let field_5ec = read_u32(this + 0x5EC);
    write_u32(this + 0x5EC, field_5ec.wrapping_sub(1));
    if (field_5ec.wrapping_sub(1) as i32) <= 0 {
        let field_348 = u32::from(read_u8(result.wrapping_add(0x348) as usize));
        write_u8(this + 0x348, field_348 as u8);
        let result_4 = call1(0x8009_63B0, this as u32);
        if result_4 != 0 {
            call2(platform::rel(0x80A2_81E0usize), this as u32, result);
            let result_6 = call1(platform::rel(0x80A2_6B30usize), this as u32);
            return result_6;
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B6_FCE8u32));
    } else {
        let field_12c = read_u32(this + 0x12C);
        if field_12c & 1 != 0 {
            let field_130 = u32::from(read_u8(this + 0x130));
            write_u8(this + 0x348, field_130 as u8);
            let field_7fbd3e5c = read_u16(((field_130 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            let result_8 = call2(0x8009_63B0, this as u32, 0x8042_C1A4);
            if result_8 != 0 {
                let result_9 = call2(platform::rel(0x80A2_81E0usize), this as u32, result);
                return result_9;
            }
            let object_348 = u32::from(read_u8(this + 0x348));
            let field_274 = read_u32(this + 0x274);
            let chosen: u32;
            if field_274 & (0x15u32.checked_shl(object_348 & 63).unwrap_or(0)) == 0 {
                let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
                write_u32(stack, 0x4330_0000);
                let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_B968usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_B968usize) + 4)));
                write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
                let global_2 = read_f32(platform::rel(0x80B2_B974usize));
                let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
                let field_ac = read_f32(this + 0xAC);
                write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
                chosen = field_7fbd3e60;
            } else {
                chosen = object_348;
            }
            let field_12c_2 = read_u32(this + 0x12C);
            if field_12c_2 & 2 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_5 = read_u32(object_60_2 + 0xD4) as usize;
                call3(method_5, this as u32, platform::rel(0x80B6_FBE8u32), chosen);
                let result_11 = call1(platform::rel(0x80A2_6B30usize), this as u32);
                return result_11;
            }
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0xD4) as usize;
            call3(method_3, this as u32, platform::rel(0x80B6_FB68u32), chosen);
        } else {
            let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
            let global_3 = read_f32(platform::rel(0x80B2_B938usize));
            write_u16(this + 0x102, field_102 as u16);
            let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
            method_call(this as u32, (this + 0xAC) as u32, global_3);
        }
    }
    let result_14 = call1(platform::rel(0x80A2_6B30usize), this as u32);
    result_14
}

/// Stores 3 fields, starting at `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80A29800` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_b4_80a29800(this: usize) {
    let field_17c = read_u32(this + 0x17C);
    let global = read_f32(platform::rel(0x80B2_BA40usize));
    let field_178 = read_u32(this + 0x178);
    write_f32(this + 0xB4, global);
    write_u32(this + 0x178, field_178 | 8);
    write_u32(this + 0x17C, field_17c | 2);
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80A29990` (`d_enemiesNP`), 32 bytes.
pub unsafe fn forward_to_8006d090_80a29990(arg3: u32) -> u32 {
    let result = call5(0x8006_D090, arg3.wrapping_add(0x1EC), arg3, platform::rel(0x80B2_B888u32), platform::rel(0x80B2_B87Cu32), platform::rel(0x80B2_B898u32));
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80A29BD0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn forward_to_8006d090_80a29bd0(arg3: u32) -> u32 {
    let result = call5(0x8006_D090, arg3.wrapping_add(0x1EC), arg3, platform::rel(0x80B2_B888u32), platform::rel(0x80B2_B87Cu32), platform::rel(0x80B2_B898u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A29D80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a29d80() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A29F00` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_800a8290_80a29f00(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_8290, arg3);
    let result_2 = call2(0x8023_A0B0, arg3.wrapping_add(0x544), platform::rel(0x80B3_AEBCu32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, arg3.wrapping_add(0x588), arg3.wrapping_add(0x548), stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_B93Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x548), arg3.wrapping_add(0x588), global);
    let global_2 = read_f32(platform::rel(0x80B2_B938usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_5 = method_call(arg3.wrapping_add(0x588), global_2);
    result_5
}

/// Calls `0x800A82A0`.
///
/// # Original (untabled)
/// - Address: `0x80A29F80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a82a0_80a29f80(arg3: u32) -> u32 {
    let result = call1(0x800A_82A0, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A29F90` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_800a82b0_80a29f90(this: usize) -> u32 {
    let object_638 = read_u32(this + 0x638) as usize;
    let method_2 = read_u32(object_638 + 0xA0) as usize;
    call6(method_2, (this + 0x638) as u32, platform::rel(0x80B3_AEC4u32), 0, (this + 0x62C) as u32, 0, 0);
    let field_5ec = read_u32(this + 0x5EC);
    write_u32(this + 0x5EC, field_5ec.wrapping_sub(1));
    let chosen: u32;
    if (field_5ec.wrapping_sub(1) as i32) <= 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method, this as u32, platform::rel(0x80B6_FCE8u32));
        chosen = result_2;
    } else {
        let result_3 = call1(0x800A_82B0, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2A140` (`d_enemiesNP`), 60 bytes.
pub unsafe fn do_nothing_80a2a140() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2A150` (`d_enemiesNP`), 44 bytes.
pub unsafe fn step_through_80a283c0_80a2a150(this: usize) -> u32 {
    let field_5f0 = read_u32(this + 0x5F0);
    write_u32(this + 0x5F0, field_5f0.wrapping_add(1));
    if (field_5f0.wrapping_add(1) as i32) < (9u32 as i32) {
        let result = call2(platform::rel(0x80A2_83C0usize), this as u32, field_5f0);
        return result;
    }
    if field_5f0.wrapping_add(1) != 0x10 {
        return this as u32;
    }
    let result_2 = call2(0x8006_4D10, this as u32, 1);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2A1F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2a1f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2A200` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2a200() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2A210` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80a2a210(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B6_FB68u32));
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2A260` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2a260() {
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A2A270` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80a2a270(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2A280` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8016d4b0_80a2a280(this: usize, arg4: u32) {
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
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2AEF0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a2afd0_80a2aef0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A2_AFD0usize), field_30);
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
/// - Address: `0x80A2B140` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a2b140(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A2B2F0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn test_state_80a2b2f0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_BAFCusize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let global_2 = read_f32(platform::rel(0x80B2_BAF8usize));
    let field_31c = read_f32(this + 0x31C);
    let field_318 = read_f32(this + 0x318);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    if (fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(field_31c)) as f32))) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)) {
        return 0;
    }
    let field_ac = read_f32(this + 0xAC);
    if fadds(f64::from(field_ac), f64::from(field_318)) < field_38 {
        return 0;
    }
    ((u32::from(fsubs(f64::from(field_ac), f64::from(field_318)) > fadds(f64::from(field_38), f64::from(field_40)))).leading_zeros()) >> 5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2B390` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2b390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2B3A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2b3a0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A2B3B0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80a2b3b0(this: usize) -> f32 {
    let field_714 = u32::from(read_u8(this + 0x714));
    let global = read_f32(platform::rel(0x80B2_BB00usize));
    let field_7f4d4518 = read_f32(((field_714 << 2).wrapping_add(platform::rel(0x80B2_BAE8u32))) as usize);
    write_f32(this + 0xE8, field_7f4d4518);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4d4518
}

/// Stores 2 fields, starting at `+0x6DC`.
///
/// # Original (untabled)
/// - Address: `0x80A2B3E0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_6dc_80a2b3e0(this: usize) {
    let field_850 = read_u32(this + 0x850);
    let field_7f4d44fc = u32::from(read_u16(((field_850 << 1).wrapping_add(platform::rel(0x80B2_BB04u32))) as usize));
    write_u32(this + 0x6DC, field_7f4d44fc);
    write_u32(this + 0x850, field_850 ^ 1);
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80A2B410` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800b2ee0_80a2b410(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 4);
    let field_7f4d44f8 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_BB08u32))) as usize);
    write_u32(this + 0x6E0, field_7f4d44f8);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2B460` (`d_enemiesNP`), 48 bytes.
pub unsafe fn get_0_80a2b460() -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 4, 1u32 ^ 0x8000_0000);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_BB18usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_BB18usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    fsubs(local_8, global)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2B5E0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80097c40_80a2b5e0(this: usize) -> u32 {
    call1(0x8009_7C40, this as u32);
    let result_2 = call1(platform::rel(0x80A2_B630usize), this as u32);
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

/// Calls `0x80A2B780`.
///
/// # Original (untabled)
/// - Address: `0x80A2B680` (`d_enemiesNP`), 80 bytes.
pub unsafe fn call_80a2b780_80a2b680(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A2_B780usize), this as u32);
    if result != 0 {
        let field_0 = read_u32(result as usize);
        write_u32(this + 0x718, field_0);
        let field_0_2 = read_u32(this);
        let field_470 = read_u32(result.wrapping_add(0x470) as usize);
        if field_470 == 0 {
            write_u32(result.wrapping_add(0x470) as usize, field_0_2);
        }
    }
    result
}

/// Calls `0x80A2B630`.
///
/// # Original (untabled)
/// - Address: `0x80A2B730` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_80a2b630_80a2b730(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A2_B630usize), this as u32);
    if result != 0 {
        write_u32(result.wrapping_add(0x410) as usize, 1);
        write_u32(this + 0x718, 0);
    }
    result
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2B7F0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_0_80a2b7f0(this: usize, arg4: usize) -> f32 {
    let field_348 = u32::from(read_u8(arg4 + 0x348));
    let global = read_f32(platform::rel(0x80B2_BB00usize));
    let field_7f4d44d0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_BB30u32))) as usize);
    let field_7f4d44d8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_BB28u32))) as usize);
    write_f32(this, field_7f4d44d8);
    write_f32(this + 4, global);
    write_f32(this + 8, field_7f4d44d0);
    field_7f4d44d8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2B830` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2b830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2B840` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2b840() {
}

/// Writes fixed values, starting at `+0x6E4`.
///
/// # Original (untabled)
/// - Address: `0x80A2B850` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6e4_80a2b850(this: usize) {
    write_u32(this + 0x6E4, 0);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A2B860` (`d_enemiesNP`), 32 bytes.
pub unsafe fn call_slot_d4_80a2b860(this: usize) -> u32 {
    write_u32(this + 0x6F0, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_2BF4);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2B880` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2b880() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A2B890` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a2b890() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2B8A0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_virtual_80a2b8a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F8) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, 0x8035_2CF4);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2B900` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_80024190_80a2b900(arg3: u32) -> u32 {
    call1(0x8002_4190, arg3);
    let result_2 = call1(0x8002_42C0, arg3);
    result_2
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A2B940` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a2b940(this: usize) {
    let global = read_f32(platform::rel(0x80B2_BB38usize));
    write_f32(this + 0xEC, global);
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80A2B950` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_2_80a2b950() -> u32 {
    2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2B960` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80a2b960(this: usize, arg4: u32) {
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

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A2BA30` (`d_enemiesNP`), 176 bytes.
pub unsafe fn create_80a2ba30() -> u32 {
    let result = call1(0x8016_28C0, 0x708);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_5880u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807F_5880u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5E0), platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x6CC) as usize, 0);
        write_u32(result.wrapping_add(0x6D0) as usize, 0);
        call1(0x800E_8130, result.wrapping_add(0x6DC));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_B970u32));
    }
    result
}

/// Calls `0x806B5600`.
///
/// # Original (untabled)
/// - Address: `0x80A2BE20` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_806b5600_80a2be20(this: usize) -> u32 {
    let field_700 = read_u32(this + 0x700);
    if field_700 != 0 {
        write_u32(this + 0x700, field_700.wrapping_sub(1));
    }
    let result = call2(platform::rel(0x806B_5600usize), this as u32, field_700);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2BFC0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_800690c0_80a2bfc0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x80B3_B94Cu32), platform::rel(0x80B3_B934u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B3_B94Cu32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, stack as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x544) as u32);
    let result_6 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_6
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2C070` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_8007fb80_80a2c070(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x288) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x80B2_BB78usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x5E0) as u32, this as u32, platform::rel(0x80A2_BAE0u32), platform::rel(0x80A2_BBC0u32), platform::rel(0x80A2_BC50u32), 1, field_38f, global, global, result);
    let result_3 = call1(0x8007_F900, (this + 0x5E0) as u32);
    result_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C0F0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a2c0f0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB7Cusize));
    global
}

/// Calls `0x8007F900`.
///
/// # Original (untabled)
/// - Address: `0x80A2C1F0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_8007f900_80a2c1f0(this: usize) -> u32 {
    write_u32(this + 0x6CC, 1);
    write_u32(this + 0x6D0, 1);
    let result = call1(0x8007_F900, (this + 0x5E0) as u32);
    result
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A2C220` (`d_enemiesNP`), 24 bytes.
pub unsafe fn query_0_80a2c220(this: usize) -> f32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let global = read_f32(platform::rel(0x80B2_BB44usize));
    (f64::from(field_6c8) * f64::from(global)) as f32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C240` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c240() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB60usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C250` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c250() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB50usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C260` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c260() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB54usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C270` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c270() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB58usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C280` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c280() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB68usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C290` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c290() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB64usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C2F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_0_80a2c2f0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB6Cusize));
    global
}

/// Calls `0x806B5DF0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C3F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_806b5df0_80a2c3f0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806B_5DF0usize), arg3);
    result
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C950` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2c950(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C980` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2c980(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C9B0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2c9b0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2C9E0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2c9e0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CA10` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2ca10(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CA40` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2ca40(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CA70` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2ca70(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CAA0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2caa0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Calls `0x806B59A0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CAD0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_806b59a0_80a2cad0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(platform::rel(0x806B_59A0usize), arg3, field_4);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2CB00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2cb00() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2CB10` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a2cb10() -> f32 {
    let global = read_f32(platform::rel(0x80B2_BB7Cusize));
    global
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A2CB20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a2cb20() -> u32 {
    0
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2CB30` (`d_enemiesNP`), 104 bytes.
pub unsafe fn destroy_80a2cb30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
        call2(0x802B_E7C0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2CBA0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_800e8160_80a2cba0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x800E_8160, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
            call2(0x8007_F810, arg3.wrapping_add(0x5E0), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x584) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80A2CF00` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80a2cf00() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x80B6_FED0u32), platform::rel(0x80A2_CEA0u32), 0x28, 6);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2CF20` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a2cf20(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A2CFF0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a2d0d0_80a2cff0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A2_D0D0usize), field_30);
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
/// - Address: `0x80A2D240` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a2d240(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80A2D320` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80a2d320(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2D350` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2d350() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2D360` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2d360() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2D370` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2d370() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2D380` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2d380() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2D390` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80a2d390(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A2D3F0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn create_80a2d3f0() -> u32 {
    let result = call1(0x8016_28C0, 0x6C8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_BFFCu32));
    }
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2D450` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2d450() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2D480` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_8006d090_80a2d480(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x80B2_BC00usize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x80B2_BC04usize));
    write_u8(this + 0x6C6, ((field_4 >> 4) & 3) as u8);
    write_u8(this + 0x666, ((field_4 >> 24) & 3) as u8);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global)));
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global_2)));
    if (field_4 >> 18) & 1 == 0 {
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, 0, platform::rel(0x80B2_BBE8u32), 0, field_b0, fadds(f64::from(field_ac), f64::from(global)), field_ac);
    } else {
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, 0, platform::rel(0x80B2_BBF4u32), 0, field_b0, fadds(f64::from(field_ac), f64::from(global)), field_ac);
    }
    write_u8(this + 0x38D, ((field_4 >> 16) & 3) as u8);
    write_u8(this + 0x284, ((field_4 >> 16) & 3) as u8);
    write_u16(this + 0x6C4, 0);
    write_u32(this + 0x134, 1);
    if (field_4 >> 12) & 0xF == 0 {
        let field_6c6 = u32::from(read_u8(this + 0x6C6));
        let global_3 = read_f32(platform::rel(0x80B2_BC08usize));
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
        if field_6c6 != 3 {
            let global_4 = read_f32(platform::rel(0x80B2_BC0Cusize));
            let global_5 = read_f32(platform::rel(0x80B2_BC04usize));
            let global_6 = read_f32(platform::rel(0x80B2_BC00usize));
            let global_7 = read_f32(platform::rel(0x80B2_BC10usize));
            write_f32(this + 0x6B4, global_3);
            let field_38f = u32::from(read_u8(this + 0x38F));
            write_f32(this + 0x6B8, global_3);
            write_f32(this + 0x6BC, global_3);
            write_f32(this + 0x698, global_4);
            write_f32(this + 0x69C, global_5);
            write_f32(this + 0x6A0, global_6);
            write_f32(this + 0x6A4, global_7);
            write_u32(this + 0x6A8, 0x8002_0BF0);
            write_u32(this + 0x6AC, 0x8002_0E70);
            write_u32(this + 0x6B0, 0);
            let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x534) as u32, this as u32, (this + 0x698) as u32, 3, field_38f, (this + 0x6B4) as u32, 0x8002_0E70, 0x8002_0BF0, global_6, global_5, global_4, global_3);
            write_u32(this + 0x600, 3);
            let result_4 = call1(0x8005_FB90, (field_4 >> 16) & 3);
            if result_4 != 0 {
                write_u32(this + 0x56C, result_4);
            }
            write_u32(this + 0x580, 0x8002_1180);
            write_u32(this + 0x584, 0x8002_1170);
            write_u32(this + 0x588, 0x8002_11A0);
            call4(0x8007_F900, (this + 0x534) as u32, 0x8002_11A0, 0x8002_1170, 0x8002_1180);
            let global_8 = read_f32(platform::rel(0x80B2_BC08usize));
            write_f32(this + 0xEC, global_8);
            write_u16(this + 0x6C4, 1);
        }
    }
    let field_b0_2 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32) -> u32);
    method_call(this as u32, field_b0_2);
    write_u16(this + 0x6C0, 4);
    write_u8(this + 0x67F, 1);
    let global_9 = read_u32(0x8042_9EE8);
    call4(0x8009_25F0, global_9, (this + 0xAC) as u32, ((field_4 >> 4) & 3) | (field_4.rotate_left(20) & 0xF00), ((field_4 >> 16) & 3) as i8 as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2D6F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2d6f0() -> u32 {
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A2D700` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_8007f950_80a2d700(this: usize) -> u32 {
    let field_6c4 = u32::from(read_u16(this + 0x6C4));
    if field_6c4 != 0 {
        call1(0x8007_F950, (this + 0x534) as u32);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2D740` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8007f810_80a2d740(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x534), 0xFFFF_FFFF);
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
/// - Address: `0x80A2D7B0` (`d_enemiesNP`), 332 bytes.
pub unsafe fn create_80a2d7b0() -> u32 {
    let result = call1(0x8016_28C0, 0xB80);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_C388u32));
        write_u32(result.wrapping_add(0x524) as usize, platform::rel(0x80B3_C608u32));
        write_u32(result.wrapping_add(0x528) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x52C), platform::rel(0x80B3_C608u32));
        write_u32(result.wrapping_add(0x548) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x54C));
        call1(0x8016_9CD0, result.wrapping_add(0x58C));
        call1(0x8016_9CD0, result.wrapping_add(0x5CC));
        write_u32(result.wrapping_add(0x60C) as usize, 0);
        write_u32(result.wrapping_add(0x610) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x614) as usize, 0);
        write_u32(result.wrapping_add(0x618) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x61C));
        write_u32(result.wrapping_add(0x610) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x638) as usize, 0);
        write_u32(result.wrapping_add(0x63C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x640) as usize, 0);
        write_u32(result.wrapping_add(0x644) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x648));
        write_u32(result.wrapping_add(0x63C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x664) as usize, 0);
        write_u32(result.wrapping_add(0x668) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x66C) as usize, 0);
        write_u32(result.wrapping_add(0x670) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x674));
        write_u32(result.wrapping_add(0x668) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x690) as usize, 0);
        call1(0x8016_8D10, result.wrapping_add(0x694));
        write_u32(result.wrapping_add(0x694) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x6CC));
        write_u32(result.wrapping_add(0x6CC) as usize, platform::rel(0x80B3_30E0u32));
        call5(0x802D_C9A0, result.wrapping_add(0x704), platform::rel(0x80A2_D940u32), platform::rel(0x80A2_D9B0u32), 0x88, 8);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2D900` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a2d900(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2DA20` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_80a2dfe0_80a2da20(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0xB54, (field_4 & 0xF).wrapping_mul(0x3C));
    call1(platform::rel(0x80A2_DFE0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_BC50usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB5C, field_b0);
    write_u8(this + 0x36D, 4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_BC2Cu32), field_b0);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_2 = read_f32(platform::rel(0x80B2_BC58usize));
    let global_3 = read_f32(platform::rel(0x80B2_BC54usize));
    let global_4 = read_f32(platform::rel(0x80B2_BC5Cusize));
    let global_5 = read_f32(platform::rel(0x80B2_BC60usize));
    write_f32(this + 0x114, global_3);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_5);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_0010u32), global_4, global_2, global_3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2DB00` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_80a2e450_80a2db00(this: usize) -> u32 {
    let field_b72 = u32::from(read_u16(this + 0xB72));
    if field_b72 != 0 {
        write_u16(this + 0xB72, field_b72.wrapping_sub(1) as u16);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_b72);
    call1(platform::rel(0x80A2_E450usize), this as u32);
    call1(platform::rel(0x80A2_E7E0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2DB70` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_80a2e8f0_80a2db70(this: usize) -> u32 {
    let object_54c = read_u32(this + 0x54C) as usize;
    let method_2 = read_u32(object_54c + 0x14) as usize;
    call1(method_2, (this + 0x54C) as u32);
    let field_b78 = u32::from(read_u16(this + 0xB78));
    if field_b78 != 0 {
        let object_58c = read_u32(this + 0x58C) as usize;
        let method = read_u32(object_58c + 0x14) as usize;
        call1(method, (this + 0x58C) as u32);
    } else {
        let object_5cc = read_u32(this + 0x5CC) as usize;
        let method_3 = read_u32(object_5cc + 0x14) as usize;
        call1(method_3, (this + 0x5CC) as u32);
    }
    call1(platform::rel(0x80A2_E8F0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A2DBF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a2dbf0() -> u32 {
    1
}

/// Calls `0x80A2DC00`.
///
/// # Original (untabled)
/// - Address: `0x80A2DC60` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a2dc00_80a2dc60(arg3: u32) -> u32 {
    call1(platform::rel(0x80A2_DC00usize), arg3);
    1
}

/// Calls `0x80A2DC30`.
///
/// # Original (untabled)
/// - Address: `0x80A2DC90` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a2dc30_80a2dc90(arg3: u32) -> u32 {
    call1(platform::rel(0x80A2_DC30usize), arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2DDC0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80065b80_80a2ddc0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x19B {
        let field_134 = read_u32(object_4 + 0x134);
        call4(0x8006_5B80, object_4 as u32, field_134, 0, object_4 as u32);
        let result_2 = call3(platform::rel(0x80A2_DCC0usize), arg3, arg4, arg5 as u32);
        chosen = result_2;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2DE40` (`d_enemiesNP`), 416 bytes.
pub unsafe fn step_through_80097ea0_80a2de40(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8009_7EA0, this as u32);
    call5(0x8016_C890, platform::rel(0x80B3_C2F4u32), 0, (this + 0xB44) as u32, 0, 0);
    let result_3 = call5(0x8016_C890, platform::rel(0x80B3_C30Cu32), 0, (this + 0xB44) as u32, 0, 0);
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    method_call(result_3, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_5 = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result_5 as usize));
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global = read_f32(platform::rel(0x80B2_BC64usize));
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, field_90);
    write_f32(stack + 0x14, field_94);
    write_f32(stack + 0x18, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0x10) as u32, field_94, field_90);
    let global_2 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_2, 0x1D1, stack as u32, 0);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x3E8) as usize;
    let result_9 = call1(method, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result_9 as i8 as u32, 0);
    let result_11 = call1(0x8009_F630, object_4 as u32);
    if (result_11 as i32) >= 0 {
        if field_0 < 4 {
            let global_3 = read_f32(0x8042_CC88);
            let global_4 = read_f32(0x8042_CC8C);
            let global_5 = read_u32(0x8042_A050);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
            method_call(global_5, this as u32, result_11, field_0, global_3, global_4);
        } else {
            if field_0 == 0x32 {
                let global_6 = read_f32(platform::rel(0x80B2_BC58usize));
                let global_7 = read_u32(0x8042_A050);
                let global_8 = read_f32(platform::rel(0x80B2_BC68usize));
                let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, f32, f32) -> u32);
                method_call(global_7, this as u32, result_11, global_6, global_8);
            }
        }
    }
    call2(0x8006_4D10, this as u32, 1);
    1
}

/// Stores 8 fields, starting at `+0xB72`.
///
/// # Original (untabled)
/// - Address: `0x80A2EF20` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_b72_80a2ef20(this: usize) {
    let global = read_f32(platform::rel(0x80B2_BC58usize));
    write_u16(this + 0xB72, 0);
    write_f32(this + 0xEC, global);
    write_u16(this + 0xB74, 0);
    write_u32(this + 0xB64, 0);
    write_u16(this + 0xB68, 0);
    write_u16(this + 0xB6A, 0);
    write_u16(this + 0xB78, 0xFF);
    write_u16(this + 0xB7A, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2EF60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2ef60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2F1D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2f1d0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2F1E0` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_8006cde0_80a2f1e0(this: usize) -> u32 {
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_7f4d4304 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_BCFCu32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_102.wrapping_sub(field_7f4d4304) as u16);
        chosen = field_7f4d4304;
        chosen_2 = field_459.rotate_left(1) & 0x1FE;
    } else {
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let field_7f4d4304_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_BCFCu32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_102_2.wrapping_add(field_7f4d4304_2) as u16);
        chosen = platform::rel(0x80B2_BCFCu32);
        chosen_2 = field_102_2;
    }
    call3(0x8006_CDE0, this as u32, chosen, chosen_2);
    call1(0x8006_CD40, this as u32);
    let object_610 = read_u32(this + 0x610) as usize;
    let method = read_u32(object_610 + 0x14) as usize;
    call1(method, (this + 0x610) as u32);
    let object_58c = read_u32(this + 0x58C) as usize;
    let method_2 = read_u32(object_58c + 0x1C) as usize;
    call1(method_2, (this + 0x58C) as u32);
    let result_5 = call2(0x8006_4F50, this as u32, 0);
    result_5
}

/// Calls `0x80A2F170`.
///
/// # Original (untabled)
/// - Address: `0x80A2F2A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a2f170_80a2f2a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_F170usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2F2B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2f2b0() {
}

/// Calls `0x80A2F1E0`.
///
/// # Original (untabled)
/// - Address: `0x80A2F2C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a2f1e0_80a2f2c0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_F1E0usize), arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2F2D0` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_802dca98_80a2f2d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x704), platform::rel(0x80A2_D9B0u32), 0x88, 8);
        if arg3.wrapping_add(0x6CC) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x6CC), 0);
        }
        if arg3.wrapping_add(0x694) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x694), 0);
        }
        call2(0x8016_76A0, arg3.wrapping_add(0x668), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x63C), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x610), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x5CC), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x58C), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x54C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2F3C0` (`d_enemiesNP`), 680 bytes.
pub unsafe fn step_through_8015f7c0_80a2f3c0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_C650usize));
    let global_2 = read_u32(platform::rel(0x80B3_C654usize));
    let global_3 = read_u32(platform::rel(0x80B3_C658usize));
    let global_4 = read_u32(platform::rel(0x80B3_C65Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_C660usize));
    let global_6 = read_u32(platform::rel(0x80B3_C664usize));
    let global_7 = read_u32(platform::rel(0x80B3_C668usize));
    let global_8 = read_u32(platform::rel(0x80B3_C66Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_C670usize));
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
    method_call(platform::rel(0x80B7_0010u32), platform::rel(0x80B3_C6BCu32), platform::rel(0x80B3_C668u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_0010usize), platform::rel(0x80B3_C754u32));
    write_u32(platform::rel(0x80B7_001Cusize), local_68);
    write_u32(platform::rel(0x80B7_0020usize), local_6c);
    write_u32(platform::rel(0x80B7_0024usize), local_70);
    write_u32(platform::rel(0x80B7_0028usize), local_5c);
    write_u32(platform::rel(0x80B7_002Cusize), local_60);
    write_u32(platform::rel(0x80B7_0030usize), local_64);
    write_u32(platform::rel(0x80B7_0034usize), local_50);
    write_u32(platform::rel(0x80B7_0038usize), local_54);
    write_u32(platform::rel(0x80B7_003Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0010u32), platform::rel(0x80A2_F670u32), platform::rel(0x80B7_0000u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B3_C674usize));
    let global_11 = read_u32(platform::rel(0x80B3_C678usize));
    let global_12 = read_u32(platform::rel(0x80B3_C67Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_C680usize));
    let global_14 = read_u32(platform::rel(0x80B3_C684usize));
    let global_15 = read_u32(platform::rel(0x80B3_C688usize));
    let global_16 = read_u32(platform::rel(0x80B3_C68Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_C690usize));
    let global_18 = read_u32(platform::rel(0x80B3_C694usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A2_F740usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B3_C68Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_004Cu32), platform::rel(0x80B3_C6DCu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0058usize), local_44);
    write_u32(platform::rel(0x80B7_005Cusize), local_48);
    write_u32(platform::rel(0x80B7_0060usize), local_4c);
    write_u32(platform::rel(0x80B7_0064usize), local_38);
    write_u32(platform::rel(0x80B7_0068usize), local_3c);
    write_u32(platform::rel(0x80B7_006Cusize), local_40);
    write_u32(platform::rel(0x80B7_0070usize), local_2c);
    write_u32(platform::rel(0x80B7_0074usize), local_30);
    write_u32(platform::rel(0x80B7_0078usize), local_34);
    write_u32(platform::rel(0x80B7_004Cusize), platform::rel(0x80B3_C720u32));
    write_u32(platform::rel(0x80B7_007Cusize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_004Cu32), platform::rel(0x80A2_F6D0u32), platform::rel(0x80B7_0040u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B3_C698usize));
    let global_20 = read_u32(platform::rel(0x80B3_C69Cusize));
    let global_21 = read_u32(platform::rel(0x80B3_C6A0usize));
    let global_22 = read_u32(platform::rel(0x80B3_C6A4usize));
    let global_23 = read_u32(platform::rel(0x80B3_C6A8usize));
    let global_24 = read_u32(platform::rel(0x80B3_C6ACusize));
    let global_25 = read_u32(platform::rel(0x80B3_C6B0usize));
    let global_26 = read_u32(platform::rel(0x80B3_C6B4usize));
    let global_27 = read_u32(platform::rel(0x80B3_C6B8usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A2_F730usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B3_C6B0u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_008Cu32), platform::rel(0x80B3_C6FCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0098usize), local_20);
    write_u32(platform::rel(0x80B7_009Cusize), local_24);
    write_u32(platform::rel(0x80B7_00A0usize), local_28);
    write_u32(platform::rel(0x80B7_00A4usize), local_14);
    write_u32(platform::rel(0x80B7_00A8usize), local_18);
    write_u32(platform::rel(0x80B7_00ACusize), local_1c);
    write_u32(platform::rel(0x80B7_00B0usize), local_8);
    write_u32(platform::rel(0x80B7_00B4usize), local_c);
    write_u32(platform::rel(0x80B7_00B8usize), local_10);
    write_u32(platform::rel(0x80B7_008Cusize), platform::rel(0x80B3_C720u32));
    write_u32(platform::rel(0x80B7_00BCusize), result_6);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_008Cu32), platform::rel(0x80A2_F6D0u32), platform::rel(0x80B7_0080u32), local_c, local_8, local_1c, local_18, local_14);
    result_8
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A2F750` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a2f830_80a2f750(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A2_F830usize), field_30);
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
/// - Address: `0x80A2F9A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a2f9a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2FB70` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a2fb70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A030, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2FBD0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn destroy_80a2fbd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A030, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2FC30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2fc30() {
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A2FC40` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80a2fc40(this: usize) {
    write_u32(this, 0xFFFF_FFFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A2FC50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a2fc50() {
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A2FC60` (`d_enemiesNP`), 224 bytes.
pub unsafe fn destroy_80a2fc60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x4678), platform::rel(0x80A0_0200u32), 0xC, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x2F08), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x2738), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0xFC8), platform::rel(0x80A0_0240u32), 8, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x28), platform::rel(0x80A0_0240u32), 8, 0x1F4);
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

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80A30D30` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_2_80a30d30() -> u32 {
    2
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A30D40` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_802dca98_80a30d40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x6910), platform::rel(0x80A0_0200u32), 0xC, 4);
        if arg3.wrapping_add(0x544) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4BBC), platform::rel(0x80A0_0200u32), 0xC, 0x1F4);
            call4(0x802D_CA98, arg3.wrapping_add(0x344C), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
            call4(0x802D_CA98, arg3.wrapping_add(0x2C7C), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
            call4(0x802D_CA98, arg3.wrapping_add(0x150C), platform::rel(0x80A0_0240u32), 8, 0x1F4);
            call4(0x802D_CA98, arg3.wrapping_add(0x56C), platform::rel(0x80A0_0240u32), 8, 0x1F4);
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

/// Calls `0x80009BD0`.
///
/// # Original (untabled)
/// - Address: `0x80A30E60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80009bd0_80a30e60(arg3: u32) -> u32 {
    let result = call1(0x8000_9BD0, arg3);
    result
}

/// Calls `0x80009BD0`.
///
/// # Original (untabled)
/// - Address: `0x80A30E70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80009bd0_80a30e70(arg3: u32) -> u32 {
    let result = call1(0x8000_9BD0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A30E80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a30e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A30E90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a30e90() {
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A30EA0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn create_80a30ea0() -> u32 {
    let result = call1(0x8016_28C0, 0x5B8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_CB48u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_CB48u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A30F10` (`d_enemiesNP`), 472 bytes.
pub unsafe fn step_through_80a313c0_80a30f10(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x5A0, field_4 & 0xF);
    write_u32(this + 0x5A4, (field_4 >> 4) & 0xF);
    write_u32(this + 0x5A8, (field_4 >> 20) & 1);
    write_u32(this + 0x5AC, (field_4 >> 21) & 1);
    write_u32(this + 0x5B0, (field_4 >> 8) & 0xF);
    call5(platform::rel(0x80A3_13C0usize), this as u32, (field_4 >> 21) & 1, (field_4 >> 20) & 1, (field_4 >> 4) & 0xF, field_4 & 0xF);
    let field_5a0 = read_u32(this + 0x5A0);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    if field_5a0 == 1 {
        let field_5a4 = read_u32(this + 0x5A4);
        let global = read_f32(platform::rel(0x80B2_BEA8usize));
        let global_2 = read_f32(platform::rel(0x80B2_BEA4usize));
        let field_7f4d4180 = read_f32(((field_5a4 << 2).wrapping_add(platform::rel(0x80B2_BE80u32))) as usize);
        let global_3 = read_f32(platform::rel(0x80B2_BEA0usize));
        let field_7f4d41a0 = read_f32(((field_5a4 << 2).wrapping_add(platform::rel(0x80B2_BE60u32))) as usize);
        write_f32(this + 0xF0, global_2);
        write_f32(this + 0xEC, (f64::from(global_3) * f64::from(field_7f4d4180)) as f32);
        write_f32(this + 0xE8, (f64::from(global_3) * f64::from(field_7f4d41a0)) as f32);
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_BE3Cu32), (f64::from(global_3) * f64::from(field_7f4d41a0)) as f32, field_7f4d41a0, (f64::from(global_3) * f64::from(field_7f4d4180)) as f32, global_3);
        let global_4 = read_f32(platform::rel(0x80B2_BEACusize));
        let field_dc = read_f32(this + 0xDC);
        let field_e0 = read_f32(this + 0xE0);
        let global_5 = read_f32(platform::rel(0x80B2_BEA4usize));
        let global_6 = read_f32(platform::rel(0x80B2_BE0Cusize));
        let global_7 = read_f32(platform::rel(0x80B2_BE08usize));
        let global_8 = read_f32(platform::rel(0x80B2_BE14usize));
        let global_9 = read_f32(platform::rel(0x80B2_BE10usize));
        write_f32(this + 0x584, global_5);
        write_f32(this + 0x588, global_5);
        write_f32(this + 0x58C, (f64::from(global_4) * f64::from(field_dc)) as f32);
        write_f32(this + 0x590, (f64::from(global_4) * f64::from(field_e0)) as f32);
        write_f32(this + 0x164, global_5);
        write_f32(this + 0x168, global_5);
        write_f32(this + 0x16C, (f64::from(global_4) * f64::from(field_dc)) as f32);
        write_f32(this + 0x170, (f64::from(global_4) * f64::from(field_e0)) as f32);
        write_f32(this + 0x320, global_7);
        write_f32(this + 0x324, global_6);
        write_f32(this + 0x318, global_9);
        write_f32(this + 0x31C, global_8);
        write_u8(this + 0x36D, 0);
        chosen = (f64::from(global_4) * f64::from(field_dc)) as f32;
        chosen_2 = global_8;
        chosen_3 = global_5;
    } else {
        let field_5a4_2 = read_u32(this + 0x5A4);
        let global_10 = read_f32(platform::rel(0x80B2_BEB0usize));
        let global_11 = read_f32(platform::rel(0x80B2_BEA4usize));
        let field_7f4d4180_2 = read_f32(((field_5a4_2 << 2).wrapping_add(platform::rel(0x80B2_BE80u32))) as usize);
        let field_7f4d41a0_2 = read_f32(((field_5a4_2 << 2).wrapping_add(platform::rel(0x80B2_BE60u32))) as usize);
        write_f32(this + 0xE8, field_7f4d41a0_2);
        write_f32(this + 0xEC, field_7f4d4180_2);
        write_f32(this + 0xF0, global_11);
        write_f32(this + 0xDC, global_10);
        write_f32(this + 0xE0, global_10);
        write_f32(this + 0xE4, global_10);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_BE18u32), global_11, field_7f4d41a0_2, field_7f4d4180_2);
        let global_12 = read_f32(platform::rel(0x80B2_BDF8usize));
        let global_13 = read_f32(platform::rel(0x80B2_BDFCusize));
        let global_14 = read_f32(platform::rel(0x80B2_BE04usize));
        let global_15 = read_f32(platform::rel(0x80B2_BE00usize));
        write_f32(this + 0x320, global_12);
        write_f32(this + 0x324, global_13);
        write_f32(this + 0x318, global_15);
        write_f32(this + 0x31C, global_14);
        chosen = global_15;
        chosen_2 = global_13;
        chosen_3 = global_12;
    }
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, chosen, chosen_2, chosen_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_00D0u32));
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2C) as usize;
    call1(method_2, this as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A310F0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80a31190_80a310f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A3_1190usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A31150` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a31150(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A31180` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a31180() -> u32 {
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31270` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_800964a0_80a31270(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_00D0u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let chosen_2: u32;
        if arg4 == (this + 0x148) as u32 {
            let result_3 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
            if result_3 != 0 {
                if result_3 == 2 {
                    let chosen_3: u32;
                    if 0 != 0 {
                        let object_4 = read_u32(arg5 + 4) as usize;
                        let object_60 = read_u32(object_4 + 0x60) as usize;
                        let method_5 = read_u32(object_60 + 0x3F4) as usize;
                        let result_4 = call3(method_5, object_4 as u32, this as u32, 0);
                        chosen_3 = result_4;
                    } else {
                        chosen_3 = result_3;
                    }
                    return chosen_3;
                }
                let field_5a0 = read_u32(this + 0x5A0);
                if field_5a0 == 1 {
                    let global = read_f32(platform::rel(0x80B2_BEA0usize));
                    write_f32(this + 0xDC, global);
                    write_f32(this + 0xE0, global);
                    write_f32(this + 0xE4, global);
                }
                let field_4 = read_u32(arg5 + 4);
                let field_ec = read_f32(this + 0xEC);
                let field_e8 = read_f32(this + 0xE8);
                write_f32(stack, field_e8);
                write_f32(stack + 4, field_ec);
                let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
                let result_5 = method_call(this as u32, field_4, stack as u32, 0x8035_7BB4, 1, field_e8);
                let chosen_4: u32;
                if 0 != 0 {
                    let object_4_2 = read_u32(arg5 + 4) as usize;
                    let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
                    let method = read_u32(object_60_2 + 0x3F4) as usize;
                    let result_6 = call3(method, object_4_2 as u32, this as u32, 0);
                    chosen_4 = result_6;
                } else {
                    chosen_4 = result_5;
                }
                return chosen_4;
            }
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        let chosen_5: u32;
        if 1 != 0 {
            let object_4_3 = read_u32(arg5 + 4) as usize;
            let object_60_3 = read_u32(object_4_3 + 0x60) as usize;
            let method_2 = read_u32(object_60_3 + 0x3F4) as usize;
            let result_7 = call3(method_2, object_4_3 as u32, this as u32, 0);
            chosen_5 = result_7;
        } else {
            chosen_5 = chosen_2;
        }
        chosen = chosen_5;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x80A31270`.
///
/// # Original (untabled)
/// - Address: `0x80A313B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a31270_80a313b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A3_1270usize), arg3);
    result
}

/// Stores 7 fields, starting at `+0x598`.
///
/// # Original (untabled)
/// - Address: `0x80A31470` (`d_enemiesNP`), 104 bytes.
pub unsafe fn copy_into_598_80a31470(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x598, field_b0);
    let field_5a0 = read_u32(this + 0x5A0);
    write_f32(this + 0x59C, field_b4);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x594, field_ac);
    let field_b0_2 = read_f32(this + 0xB0);
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_38 = read_f32(pointer + 0x38);
    write_f32(this + 0x594, fsubs(f64::from(field_ac_2), f64::from(field_38)));
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_3c = read_f32(pointer_2 + 0x3C);
    write_f32(this + 0x598, fsubs(f64::from(field_3c), f64::from(field_b0_2)));
    if field_5a0 == 1 {
        write_u16(this + 0x500, 0x14);
        return field_3c;
    }
    write_u16(this + 0x500, 8);
    field_3c
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A314E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a314e0() {
}

/// Stores 18 fields, starting at `+0xDC`.
///
/// # Original (untabled)
/// - Address: `0x80A314F0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn copy_into_dc_80a314f0(this: usize, value1: f32, value2: f32, value3: f32) -> f32 {
    let field_5a0 = read_u32(this + 0x5A0);
    if field_5a0 == 1 {
        let field_dc = read_f32(this + 0xDC);
        let global = read_f32(platform::rel(0x80B2_BEB4usize));
        let global_2 = read_f32(platform::rel(0x80B2_BEA0usize));
        write_f32(this + 0xDC, fadds(f64::from(field_dc), f64::from(global)));
        if fadds(f64::from(field_dc), f64::from(global)) >= global_2 {
            write_f32(this + 0xDC, global_2);
        }
        let field_dc_2 = read_f32(this + 0xDC);
        let global_3 = read_f32(platform::rel(0x80B2_BEACusize));
        let field_584 = read_f32(this + 0x584);
        let field_588 = read_f32(this + 0x588);
        write_f32(this + 0xE0, field_dc_2);
        write_f32(this + 0xE4, field_dc_2);
        write_f32(this + 0x58C, (f64::from(global_3) * f64::from(field_dc_2)) as f32);
        write_f32(this + 0x590, (f64::from(global_3) * f64::from(field_dc_2)) as f32);
        write_f32(this + 0x164, field_584);
        write_f32(this + 0x168, field_588);
        write_f32(this + 0x16C, (f64::from(global_3) * f64::from(field_dc_2)) as f32);
        write_f32(this + 0x170, (f64::from(global_3) * f64::from(field_dc_2)) as f32);
    }
    let field_5a8 = read_u32(this + 0x5A8);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x104, field_104.wrapping_add(0x400) as u16);
    if field_5a8 == 1 {
        let field_594 = read_f32(this + 0x594);
        let field_e8 = read_f32(this + 0xE8);
        write_f32(this + 0x594, fadds(f64::from(field_594), f64::from(field_e8)));
        let pointer = read_u32(0x8042_9E00) as usize;
        let field_38 = read_f32(pointer + 0x38);
        write_f32(this + 0xAC, fadds(f64::from(fadds(f64::from(field_594), f64::from(field_e8))), f64::from(field_38)));
    } else {
        let field_ac = read_f32(this + 0xAC);
        let field_e8_2 = read_f32(this + 0xE8);
        write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_e8_2)));
    }
    let field_5ac = read_u32(this + 0x5AC);
    let chosen: f32;
    if field_5ac == 1 {
        let field_598 = read_f32(this + 0x598);
        let field_ec = read_f32(this + 0xEC);
        write_f32(this + 0x598, fsubs(f64::from(field_598), f64::from(field_ec)));
        let pointer_2 = read_u32(0x8042_9E00) as usize;
        let field_3c = read_f32(pointer_2 + 0x3C);
        write_f32(this + 0xB0, fsubs(f64::from(field_3c), f64::from(fsubs(f64::from(field_598), f64::from(field_ec)))));
        chosen = field_3c;
    } else {
        let field_b0 = read_f32(this + 0xB0);
        let field_ec_2 = read_f32(this + 0xEC);
        write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_ec_2)));
        chosen = field_b0;
    }
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return chosen;
    }
    let global_4 = read_f32(platform::rel(0x80B2_BEB8usize));
    write_f32(this + 0xB4, global_4);
    chosen
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A31610` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a31610(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A31640` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a31640(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31670` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80a31670(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A316F0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a316f0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_CDC8usize));
    let global_2 = read_u32(platform::rel(0x80B3_CDD4usize));
    let global_3 = read_u32(platform::rel(0x80B3_CDCCusize));
    let global_4 = read_u32(platform::rel(0x80B3_CDD0usize));
    let global_5 = read_u32(platform::rel(0x80B3_CDD8usize));
    let global_6 = read_u32(platform::rel(0x80B3_CDDCusize));
    let global_7 = read_u32(platform::rel(0x80B3_CDE0usize));
    let global_8 = read_u32(platform::rel(0x80B3_CDE4usize));
    let global_9 = read_u32(platform::rel(0x80B3_CDE8usize));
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
    method_call(platform::rel(0x80B7_00D0u32), platform::rel(0x80B3_CDECu32), platform::rel(0x80B3_CDE0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_00D0usize), platform::rel(0x80B3_CE10u32));
    write_u32(platform::rel(0x80B7_00DCusize), local_20);
    write_u32(platform::rel(0x80B7_00E0usize), local_24);
    write_u32(platform::rel(0x80B7_00E4usize), local_28);
    write_u32(platform::rel(0x80B7_00E8usize), local_14);
    write_u32(platform::rel(0x80B7_00ECusize), local_18);
    write_u32(platform::rel(0x80B7_00F0usize), local_1c);
    write_u32(platform::rel(0x80B7_00F4usize), local_8);
    write_u32(platform::rel(0x80B7_00F8usize), local_c);
    write_u32(platform::rel(0x80B7_00FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_00D0u32), platform::rel(0x80A3_1800u32), platform::rel(0x80B7_00C0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31860` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a31860(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A318F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a318f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31A20` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80a31a20(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B3_CE74u32), platform::rel(0x80B3_CE54u32), global);
    write_u32(this + 0x540, result);
    let result_2 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B3_CE74u32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B3_CE74u32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_6
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31B60` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c3e0_80a31b60(arg3: u32) -> u32 {
    call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x80B2_BEC0u32));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Stores 4 fields, starting at `+0x338`.
///
/// # Original (untabled)
/// - Address: `0x80A31BB0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_338_80a31bb0(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_BEE8usize));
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
/// - Address: `0x80A31C00` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_801680e0_80a31c00(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_BEECusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    write_u8(this + 0x5B8, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A31CD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a31cd0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A31CE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a31ce0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A31CF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a31cf0() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A31D00` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_80a31d00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
    let result_2 = call5(0x8019_9390, global, 0x290, field_0, stack as u32, 0);
    result_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A31EE0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn create_80a31ee0() -> u32 {
    let result = call1(0x8016_28C0, 0x6C0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_D180u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_D180u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x588) as usize, 0);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x590));
        write_u32(result.wrapping_add(0x584) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5AC) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x5B4));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A32140` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8007fda0_80a32140(this: usize) -> u32 {
    let field_6b2 = u32::from(read_u16(this + 0x6B2));
    if field_6b2 != 0 {
        write_u16(this + 0x6B2, field_6b2.wrapping_sub(1) as u16);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_6b2);
    call1(0x8007_FDA0, (this + 0x5B4) as u32);
    write_u8(this + 0x6BC, 0xFF);
    write_u8(this + 0x6BD, 0xFF);
    write_u8(this + 0x6BE, 0xFF);
    write_u8(this + 0x6BF, 0xFF);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A321B0` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_80064af0_80a321b0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_BF30usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_BF30usize) + 4)));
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
    let field_6b0 = read_u16(this + 0x6B0) as i16 as u32;
    write_u32(stack + 0x20, 0x4330_0000);
    write_u16(stack + 0x10, field_104.wrapping_add(field_6b0) as u16);
    let field_6a4 = read_u32(this + 0x6A4);
    write_u32(stack + 0x24, field_6a4 ^ 0x8000_0000);
    let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    write_f32(stack + 0x14, fadds(f64::from(field_ac), f64::from(fsubs(local_28, global))));
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((stack + 0x14) as u32, (stack + 0xC) as u32, 1, field_6b0, field_104, global as f32, field_b0, field_ac);
    let local_20 = read_f32(stack + 0x18);
    let global_2 = read_f32(platform::rel(0x80B2_BF18usize));
    let local_24 = read_f32(stack + 0x1C);
    let local_1c = read_f32(stack + 0x14);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_1c, fadds(f64::from(global_2), f64::from(local_20)), local_24);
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

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A322F0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80a322f0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x5B4));
    1
}

/// Writes fixed values, starting at `+0x6B2`.
///
/// # Original (untabled)
/// - Address: `0x80A32790` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_6b2_80a32790(this: usize) {
    write_u16(this + 0x6B2, 0x70);
    write_u32(this + 0x6AC, 0x10);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A327B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a327b0() {
}

/// Stores to `+0xF8`.
///
/// # Original (untabled)
/// - Address: `0x80A328B0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_f8_80a328b0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_BF2Cusize));
    write_f32(this + 0xF8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A328C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a328c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A32990` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a32990() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A329A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a329a0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A32A80` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8007f810_80a32a80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x5B4), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80A32B10` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80a32b10() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_D400usize));
    let global_2 = read_u32(platform::rel(0x80B3_D404usize));
    let global_3 = read_u32(platform::rel(0x80B3_D408usize));
    let global_4 = read_u32(platform::rel(0x80B3_D40Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_D410usize));
    let global_6 = read_u32(platform::rel(0x80B3_D414usize));
    let global_7 = read_u32(platform::rel(0x80B3_D418usize));
    let global_8 = read_u32(platform::rel(0x80B3_D41Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_D420usize));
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
    method_call(platform::rel(0x80B7_0110u32), platform::rel(0x80B3_D46Cu32), platform::rel(0x80B3_D418u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_0110usize), platform::rel(0x80B3_D4C8u32));
    write_u32(platform::rel(0x80B7_011Cusize), local_68);
    write_u32(platform::rel(0x80B7_0120usize), local_6c);
    write_u32(platform::rel(0x80B7_0124usize), local_70);
    write_u32(platform::rel(0x80B7_0128usize), local_5c);
    write_u32(platform::rel(0x80B7_012Cusize), local_60);
    write_u32(platform::rel(0x80B7_0130usize), local_64);
    write_u32(platform::rel(0x80B7_0134usize), local_50);
    write_u32(platform::rel(0x80B7_0138usize), local_54);
    write_u32(platform::rel(0x80B7_013Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0110u32), platform::rel(0x80A3_2D90u32), platform::rel(0x80B7_0100u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B3_D424usize));
    let global_11 = read_u32(platform::rel(0x80B3_D428usize));
    let global_12 = read_u32(platform::rel(0x80B3_D42Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_D430usize));
    let global_14 = read_u32(platform::rel(0x80B3_D434usize));
    let global_15 = read_u32(platform::rel(0x80B3_D438usize));
    let global_16 = read_u32(platform::rel(0x80B3_D43Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_D440usize));
    let global_18 = read_u32(platform::rel(0x80B3_D444usize));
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
    method_call(platform::rel(0x80B7_0150u32), platform::rel(0x80B3_D488u32), platform::rel(0x80B3_D43Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0150usize), platform::rel(0x80B3_D4C8u32));
    write_u32(platform::rel(0x80B7_015Cusize), local_44);
    write_u32(platform::rel(0x80B7_0160usize), local_48);
    write_u32(platform::rel(0x80B7_0164usize), local_4c);
    write_u32(platform::rel(0x80B7_0168usize), local_38);
    write_u32(platform::rel(0x80B7_016Cusize), local_3c);
    write_u32(platform::rel(0x80B7_0170usize), local_40);
    write_u32(platform::rel(0x80B7_0174usize), local_2c);
    write_u32(platform::rel(0x80B7_0178usize), local_30);
    write_u32(platform::rel(0x80B7_017Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0150u32), platform::rel(0x80A3_2D90u32), platform::rel(0x80B7_0140u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B3_D448usize));
    let global_20 = read_u32(platform::rel(0x80B3_D44Cusize));
    let global_21 = read_u32(platform::rel(0x80B3_D450usize));
    let global_22 = read_u32(platform::rel(0x80B3_D454usize));
    let global_23 = read_u32(platform::rel(0x80B3_D458usize));
    let global_24 = read_u32(platform::rel(0x80B3_D45Cusize));
    let global_25 = read_u32(platform::rel(0x80B3_D460usize));
    let global_26 = read_u32(platform::rel(0x80B3_D464usize));
    let global_27 = read_u32(platform::rel(0x80B3_D468usize));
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
    method_call(platform::rel(0x80B7_0190u32), platform::rel(0x80B3_D4A8u32), platform::rel(0x80B3_D460u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0190usize), platform::rel(0x80B3_D4C8u32));
    write_u32(platform::rel(0x80B7_019Cusize), local_20);
    write_u32(platform::rel(0x80B7_01A0usize), local_24);
    write_u32(platform::rel(0x80B7_01A4usize), local_28);
    write_u32(platform::rel(0x80B7_01A8usize), local_14);
    write_u32(platform::rel(0x80B7_01ACusize), local_18);
    write_u32(platform::rel(0x80B7_01B0usize), local_1c);
    write_u32(platform::rel(0x80B7_01B4usize), global_19);
    write_u32(platform::rel(0x80B7_01B8usize), local_c);
    write_u32(platform::rel(0x80B7_01BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_0190u32), platform::rel(0x80A3_2D90u32), platform::rel(0x80B7_0180u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A32DF0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a32df0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A32E80` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a32e80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A33050` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80a33230_80a33050(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_BF50usize));
    let global_2 = read_f32(platform::rel(0x80B2_BFCCusize));
    write_u32(this + 0x674, field_4 & 3);
    write_u32(this + 0x678, (field_4 >> 4) & 1);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_3230usize), fn(u32, u32, f32) -> u32);
    method_call(this as u32, field_4 & 3, global);
    let global_3 = read_f32(platform::rel(0x80B2_BFD0usize));
    write_f32(this + 0x6C8, global_3);
    let object_6a0 = read_u32(this + 0x6A0) as usize;
    let method = read_u32(object_6a0 + 8) as usize;
    call3(method, (this + 0x6A0) as u32, (this + 0x684) as u32, 2);
    let global_4 = read_f32(platform::rel(0x80B2_BFD4usize));
    write_f32(this + 0xDC, global_4);
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0xE4, global_4);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_BFA8u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_674 = read_u32(this + 0x674);
    let global_5 = read_f32(platform::rel(0x80B2_BF9Cusize));
    let global_6 = read_f32(platform::rel(0x80B2_BF98usize));
    let global_7 = read_f32(platform::rel(0x80B2_BFA4usize));
    let global_8 = read_f32(platform::rel(0x80B2_BFA0usize));
    write_u8(this + 0x36D, 2);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_7);
    if field_674 == 1 {
        let field_4_2 = read_u32(this + 4);
        write_u8(this + 0x348, ((field_4_2 >> 12) & 1) as u8);
    } else {
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32, f32, f32) -> u32);
        let result_5 = method_call(this as u32, (this + 0xAC) as u32, global_8, global_5, global_6);
        write_u8(this + 0x348, result_5 as u8);
    }
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_9 = read_f32(platform::rel(0x80B2_BF58usize));
    let global_10 = read_f32(platform::rel(0x80B2_BF5Cusize));
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x670, field_ac);
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(0x2710)) as u16);
    write_f32(platform::rel(0x80B3_D510usize), global_9);
    write_f32(platform::rel(0x80B3_D514usize), -global_9);
    write_f32(platform::rel(0x80B3_D518usize), global_10);
    write_f32(platform::rel(0x80B3_D51Cusize), -global_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_3630usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B3_D518u32), platform::rel(0x80B4_0000u32), platform::rel(0x80B3_D510u32), global_10, -global_9, global_9);
    let field_674_2 = read_u32(this + 0x674);
    if field_674_2 == 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        call2(method_3, this as u32, platform::rel(0x80B7_0218u32));
    } else {
        if field_674_2 == 2 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_2 + 0xD4) as usize;
            call2(method_4, this as u32, platform::rel(0x80B7_0298u32));
        } else {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_3 + 0xD4) as usize;
            call2(method_2, this as u32, platform::rel(0x80B7_01D8u32));
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A333F0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_virtual_80a333f0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_3 = read_u32(object_5c0 + 0x14) as usize;
    call1(method_3, (this + 0x5C0) as u32);
    let object_6a0 = read_u32(this + 0x6A0) as usize;
    let method_2 = read_u32(object_6a0 + 0x10) as usize;
    call1(method_2, (this + 0x6A0) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A33460` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a33460() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A33800` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_800b8700_80a33800(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_C008usize));
    let global_2 = read_f32(platform::rel(0x80B2_C00Cusize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_BFCCusize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_C010usize));
    write_u32(stack + 0x20, 0);
    let global_5 = read_f32(platform::rel(0x80B2_BF50usize));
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
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_3)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 3);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_3)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_4);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global_2);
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_BF48u32), global_4, global_2, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_3)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A33BC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a33bc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A33DB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a33db0() {
}

/// Stores 3 fields, starting at `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80A33EB0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_f4_80a33eb0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_BF50usize));
    let global_2 = read_f32(platform::rel(0x80B2_C028usize));
    write_f32(this + 0xF4, global);
    write_f32(this + 0x11C, global_2);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A33EE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a33ee0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A33FF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a33ff0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34070` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_800a16a0_80a34070(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_16A0, this as u32);
    let object_459 = u32::from(read_u8(this + 0x459));
    let field_7fbd3e60 = u32::from(read_u8(object_459.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x80B2_BF50usize));
    write_u32(stack, 0x4330_0000);
    let object_348 = u32::from(read_u8(this + 0x348));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_BFE0usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_BFE0usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let field_7fbd3e60_2 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global_3 = read_f32(platform::rel(0x80B2_BF74usize));
    let global_4 = read_f32(platform::rel(0x80B2_BF78usize));
    let global_5 = read_f32(0x8042_C1C0);
    let global_6 = read_f32(platform::rel(0x80B2_C038usize));
    let global_7 = read_f32(platform::rel(0x80B2_BF7Cusize));
    write_f32(this + 0xEC, global_4);
    let global_8 = read_f32(platform::rel(0x80B2_BFD8usize));
    write_f32(this + 0xE8, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x11C, global_6);
    write_f32(this + 0x114, global_7);
    write_u16(this + 0x102, ((field_7fbd3e60_2 as i8 as u32).wrapping_mul(0x2710)) as u16);
    let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x630) as u32, 0, 0x8043_0000, platform::rel(0x80B2_BF58u32), 0x8042_C1A0, global_8, global_5, global, global_7, (f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32, global_4);
    let global_9 = read_f32(platform::rel(0x80B2_BFD8usize));
    let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
    let result_3 = method_call((this + 0x604) as u32, 0, global_9);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A34160` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a34160() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34170` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8006cd90_80a34170(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_604 = read_u32(this + 0x604) as usize;
    let method_3 = read_u32(object_604 + 0x14) as usize;
    call1(method_3, (this + 0x604) as u32);
    let object_630 = read_u32(this + 0x630) as usize;
    let method_2 = read_u32(object_630 + 0x14) as usize;
    call1(method_2, (this + 0x630) as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    if field_348 == field_459 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x190) as u16);
    } else {
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_sub(0x190) as u16);
    }
    let object_459 = u32::from(read_u8(this + 0x459));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd3e60 = u32::from(read_u8(object_459.wrapping_sub(0x7FBD_3E60) as usize));
    write_u16(this + 0x102, (field_102.wrapping_add(((field_7fbd3e60 as i8 as u32).wrapping_mul(0x1E)) as i16 as u32)) as u16);
    0x8042_C1A0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34440` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a33ab0_80a34440(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_BF50usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A3_3AB0usize), fn(u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B3_D960u32), global);
    let global_2 = read_f32(platform::rel(0x80B2_BF50usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_2 = method_call(arg3.wrapping_add(0x584), global_2);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A34490` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a34490() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A344A0` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_8016a780_80a344a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x684), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x5BC) != 0 {
            call2(0x8016_5E70, arg3.wrapping_add(0x630), 0xFFFF_FFFF);
            call2(0x8016_76A0, arg3.wrapping_add(0x604), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34570` (`d_enemiesNP`), 848 bytes.
pub unsafe fn step_through_8015f7c0_80a34570() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_BFD4usize));
    let global_2 = read_u32(platform::rel(0x80B3_D808usize));
    let global_3 = read_u32(platform::rel(0x80B3_D80Cusize));
    let global_4 = read_u32(platform::rel(0x80B3_D810usize));
    let global_5 = read_u32(platform::rel(0x80B3_D814usize));
    let global_6 = read_u32(platform::rel(0x80B3_D818usize));
    let global_7 = read_u32(platform::rel(0x80B3_D81Cusize));
    let global_8 = read_u32(platform::rel(0x80B3_D820usize));
    let global_9 = read_u32(platform::rel(0x80B3_D824usize));
    let global_10 = read_u32(platform::rel(0x80B3_D828usize));
    write_f32(platform::rel(0x80B7_01C0usize), global);
    write_f32(platform::rel(0x80B7_01C4usize), global);
    write_f32(platform::rel(0x80B7_01C8usize), global);
    write_u32(stack + 0x6C, global_2);
    write_u32(stack + 0x70, global_3);
    write_u32(stack + 0x74, global_4);
    write_u32(stack + 0x78, global_5);
    write_u32(stack + 0x7C, global_6);
    write_u32(stack + 0x80, global_7);
    write_u32(stack + 0x84, global_8);
    write_u32(stack + 0x88, global_9);
    write_u32(stack + 0x8C, global_10);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_01D8u32), platform::rel(0x80B3_D898u32), platform::rel(0x80B3_D820u32), global_9, global_8, global_7, global_6, global_5);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_01D8usize), platform::rel(0x80B3_D92Cu32));
    write_u32(platform::rel(0x80B7_01E4usize), local_8c);
    write_u32(platform::rel(0x80B7_01E8usize), local_90);
    write_u32(platform::rel(0x80B7_01ECusize), local_94);
    write_u32(platform::rel(0x80B7_01F0usize), local_80);
    write_u32(platform::rel(0x80B7_01F4usize), local_84);
    write_u32(platform::rel(0x80B7_01F8usize), local_88);
    write_u32(platform::rel(0x80B7_01FCusize), local_74);
    write_u32(platform::rel(0x80B7_0200usize), local_78);
    write_u32(platform::rel(0x80B7_0204usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_01D8u32), platform::rel(0x80A3_48C0u32), platform::rel(0x80B7_01CCu32), local_78, local_74, local_88, local_84, local_80);
    let global_11 = read_u32(platform::rel(0x80B3_D82Cusize));
    let global_12 = read_u32(platform::rel(0x80B3_D830usize));
    let global_13 = read_u32(platform::rel(0x80B3_D834usize));
    let global_14 = read_u32(platform::rel(0x80B3_D838usize));
    let global_15 = read_u32(platform::rel(0x80B3_D83Cusize));
    let global_16 = read_u32(platform::rel(0x80B3_D840usize));
    let global_17 = read_u32(platform::rel(0x80B3_D844usize));
    let global_18 = read_u32(platform::rel(0x80B3_D848usize));
    let global_19 = read_u32(platform::rel(0x80B3_D84Cusize));
    write_u32(stack + 0x48, global_11);
    write_u32(stack + 0x4C, global_12);
    write_u32(stack + 0x50, global_13);
    write_u32(stack + 0x54, global_14);
    write_u32(stack + 0x58, global_15);
    write_u32(stack + 0x5C, global_16);
    write_u32(stack + 0x60, global_17);
    write_u32(stack + 0x64, global_18);
    write_u32(stack + 0x68, global_19);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0218u32), platform::rel(0x80B3_D8BCu32), platform::rel(0x80B3_D844u32), global_18, global_17, global_16, global_15, global_14);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_0218usize), platform::rel(0x80B3_D92Cu32));
    write_u32(platform::rel(0x80B7_0224usize), local_68);
    write_u32(platform::rel(0x80B7_0228usize), local_6c);
    write_u32(platform::rel(0x80B7_022Cusize), local_70);
    write_u32(platform::rel(0x80B7_0230usize), local_5c);
    write_u32(platform::rel(0x80B7_0234usize), local_60);
    write_u32(platform::rel(0x80B7_0238usize), local_64);
    write_u32(platform::rel(0x80B7_023Cusize), local_50);
    write_u32(platform::rel(0x80B7_0240usize), local_54);
    write_u32(platform::rel(0x80B7_0244usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0218u32), platform::rel(0x80A3_48C0u32), platform::rel(0x80B7_0208u32), local_54, local_50, local_64, local_60, local_5c);
    let global_20 = read_u32(platform::rel(0x80B3_D850usize));
    let global_21 = read_u32(platform::rel(0x80B3_D854usize));
    let global_22 = read_u32(platform::rel(0x80B3_D858usize));
    let global_23 = read_u32(platform::rel(0x80B3_D85Cusize));
    let global_24 = read_u32(platform::rel(0x80B3_D860usize));
    let global_25 = read_u32(platform::rel(0x80B3_D864usize));
    let global_26 = read_u32(platform::rel(0x80B3_D868usize));
    let global_27 = read_u32(platform::rel(0x80B3_D86Cusize));
    let global_28 = read_u32(platform::rel(0x80B3_D870usize));
    write_u32(stack + 0x24, global_20);
    write_u32(stack + 0x28, global_21);
    write_u32(stack + 0x2C, global_22);
    write_u32(stack + 0x30, global_23);
    write_u32(stack + 0x34, global_24);
    write_u32(stack + 0x38, global_25);
    write_u32(stack + 0x3C, global_26);
    write_u32(stack + 0x40, global_27);
    write_u32(stack + 0x44, global_28);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0258u32), platform::rel(0x80B3_D8E0u32), platform::rel(0x80B3_D868u32), global_27, global_26, global_25, global_24, global_23);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0258usize), platform::rel(0x80B3_D92Cu32));
    write_u32(platform::rel(0x80B7_0264usize), local_44);
    write_u32(platform::rel(0x80B7_0268usize), local_48);
    write_u32(platform::rel(0x80B7_026Cusize), local_4c);
    write_u32(platform::rel(0x80B7_0270usize), local_38);
    write_u32(platform::rel(0x80B7_0274usize), local_3c);
    write_u32(platform::rel(0x80B7_0278usize), local_40);
    write_u32(platform::rel(0x80B7_027Cusize), local_2c);
    write_u32(platform::rel(0x80B7_0280usize), local_30);
    write_u32(platform::rel(0x80B7_0284usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0258u32), platform::rel(0x80A3_48C0u32), platform::rel(0x80B7_0248u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_29 = read_u32(platform::rel(0x80B3_D874usize));
    let global_30 = read_u32(platform::rel(0x80B3_D878usize));
    let global_31 = read_u32(platform::rel(0x80B3_D87Cusize));
    let global_32 = read_u32(platform::rel(0x80B3_D880usize));
    let global_33 = read_u32(platform::rel(0x80B3_D884usize));
    let global_34 = read_u32(platform::rel(0x80B3_D888usize));
    let global_35 = read_u32(platform::rel(0x80B3_D88Cusize));
    let global_36 = read_u32(platform::rel(0x80B3_D890usize));
    let global_37 = read_u32(platform::rel(0x80B3_D894usize));
    write_u32(stack, global_29);
    write_u32(stack + 4, global_30);
    write_u32(stack + 8, global_31);
    write_u32(stack + 0xC, global_32);
    write_u32(stack + 0x10, global_33);
    write_u32(stack + 0x14, global_34);
    write_u32(stack + 0x18, global_35);
    write_u32(stack + 0x1C, global_36);
    write_u32(stack + 0x20, global_37);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0298u32), platform::rel(0x80B3_D908u32), platform::rel(0x80B3_D88Cu32), global_36, global_35, global_34, global_33, global_32);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0298usize), platform::rel(0x80B3_D92Cu32));
    write_u32(platform::rel(0x80B7_02A4usize), local_20);
    write_u32(platform::rel(0x80B7_02A8usize), local_24);
    write_u32(platform::rel(0x80B7_02ACusize), local_28);
    write_u32(platform::rel(0x80B7_02B0usize), local_14);
    write_u32(platform::rel(0x80B7_02B4usize), local_18);
    write_u32(platform::rel(0x80B7_02B8usize), local_1c);
    write_u32(platform::rel(0x80B7_02BCusize), global_29);
    write_u32(platform::rel(0x80B7_02C0usize), local_c);
    write_u32(platform::rel(0x80B7_02C4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_0298u32), platform::rel(0x80A3_48C0u32), platform::rel(0x80B7_0288u32), local_c, global_29, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34920` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a34920(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A349B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a349b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34AD0` (`d_enemiesNP`), 356 bytes.
pub unsafe fn step_through_80a34c40_80a34ad0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80A3_4C40usize), this as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 8) & 1 == 0 {
        let global = read_f32(platform::rel(0x80B2_C090usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        write_u8(this + 0x36D, 2);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_C040u32));
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_C08Cusize));
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_2);
        write_u8(this + 0x36D, 3);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_C064u32));
    }
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_3 = read_f32(platform::rel(0x80B2_C094usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(platform::rel(0x80B2_C098usize));
    let global_6 = read_f32(0x8042_BB0C);
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_3);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_3);
    write_f32(stack, global_6);
    write_f32(stack + 4, global_6);
    write_f32(stack + 8, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(stack + 0xC, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(this + 0x338, global_6);
    write_f32(this + 0x33C, global_6);
    write_f32(this + 0x340, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(this + 0x344, fadds(f64::from(global_5), f64::from(global_4)));
    write_u16(this + 0x102, 0);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0x328, global_4);
    write_f32(this + 0x32C, global_6);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 0, 7, 7, global_4, global_6, global_3);
    call1(platform::rel(0x80A3_50E0usize), this as u32);
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x80);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_02D8u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34D30` (`d_enemiesNP`), 404 bytes.
pub unsafe fn step_through_80064f50_80a34d30(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 8) & 1 == 0 {
        let global = read_f32(platform::rel(0x80B2_C088usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_C08Cusize));
        write_f32(this + 0xDC, global_2);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_2);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80A34DD0`.
///
/// # Original (untabled)
/// - Address: `0x80A34DC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a34dd0_80a34dc0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A3_4DD0usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A34DD0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80a34dd0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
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
    method_call((stack + 0x20) as u32, (stack + 0xC) as u32, 1, field_b0, field_b4);
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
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
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x14, field_464);
    write_f32(stack + 0x18, field_468);
    write_f32(stack + 0x1C, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, (stack + 0x14) as u32, field_468, field_46c);
    let result_8 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_8
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A34ED0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a34ed0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80168FE0`.
///
/// # Original (untabled)
/// - Address: `0x80A34F70` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80168fe0_80a34f70(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_C09Cusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x584), global);
    result
}

/// Calls the virtual method in slot `+0x3FC`.
///
/// # Original (untabled)
/// - Address: `0x80A35340` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_3fc_80a35340(_arg3: u32, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let global = read_f32(platform::rel(0x80B2_C0E8usize));
    let method = read_u32(object_60 + 0x3FC) as usize;
    let field_e8 = read_f32(arg4 + 0xE8);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(arg4 as u32, 1, 0, 0, global, field_e8);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A35460` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a35460() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A354C0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80096240_80a354c0(this: usize) -> u32 {
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result as u8);
    let field_7fbd3e5c = read_u16(((result.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let result_2 = call2(0x800A_16A0, this as u32, 0x8042_C1A4);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A35510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a35510(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35520` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80a35520(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Calls `0x80A35570`.
///
/// # Original (untabled)
/// - Address: `0x80A35590` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a35570_80a35590(arg3: u32) -> u32 {
    call1(platform::rel(0x80A3_5570usize), arg3);
    1
}

/// Calls `0x80A35570`.
///
/// # Original (untabled)
/// - Address: `0x80A355C0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a35570_80a355c0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A3_5570usize), arg3);
    1
}

/// Calls `0x80A35570`.
///
/// # Original (untabled)
/// - Address: `0x80A355F0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a35570_80a355f0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A3_5570usize), arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35620` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80a35620(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80A356D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7e90_80a356d0(arg3: u32) -> u32 {
    let result = call1(0x800A_7E90, arg3);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80A356E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80a356e0(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A356F0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_80a35170_80a356f0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A3_5170usize), arg3);
    let result_2 = call1(0x800A_7F40, arg3);
    result_2
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A35730` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a35730() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A35740` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a35740() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A35750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a35750() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35760` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_8015f9f0_80a35760(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5BC) != 0 {
            if arg3.wrapping_add(0x628) != 0 {
                if arg3.wrapping_add(0x628) != 0 {
                    if arg3.wrapping_add(0x668) != 0 {
                        if arg3.wrapping_add(0x668) != 0 {
                            if arg3.wrapping_add(0x680) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x680), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x62C) != 0 {
                        if arg3.wrapping_add(0x62C) != 0 {
                            if arg3.wrapping_add(0x644) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x644), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x5BC), platform::rel(0x80A0_0240u32), 8, 7);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35860` (`d_enemiesNP`), 680 bytes.
pub unsafe fn step_through_8015f7c0_80a35860() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_DC30usize));
    let global_2 = read_u32(platform::rel(0x80B3_DC34usize));
    let global_3 = read_u32(platform::rel(0x80B3_DC38usize));
    let global_4 = read_u32(platform::rel(0x80B3_DC3Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_DC40usize));
    let global_6 = read_u32(platform::rel(0x80B3_DC44usize));
    let global_7 = read_u32(platform::rel(0x80B3_DC48usize));
    let global_8 = read_u32(platform::rel(0x80B3_DC4Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_DC50usize));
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
    method_call(platform::rel(0x80B7_02D8u32), platform::rel(0x80B3_DC9Cu32), platform::rel(0x80B3_DC48u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_02D8usize), platform::rel(0x80B3_DD30u32));
    write_u32(platform::rel(0x80B7_02E4usize), local_68);
    write_u32(platform::rel(0x80B7_02E8usize), local_6c);
    write_u32(platform::rel(0x80B7_02ECusize), local_70);
    write_u32(platform::rel(0x80B7_02F0usize), local_5c);
    write_u32(platform::rel(0x80B7_02F4usize), local_60);
    write_u32(platform::rel(0x80B7_02F8usize), local_64);
    write_u32(platform::rel(0x80B7_02FCusize), local_50);
    write_u32(platform::rel(0x80B7_0300usize), local_54);
    write_u32(platform::rel(0x80B7_0304usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_02D8u32), platform::rel(0x80A3_5B10u32), platform::rel(0x80B7_02C8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B3_DC54usize));
    let global_11 = read_u32(platform::rel(0x80B3_DC58usize));
    let global_12 = read_u32(platform::rel(0x80B3_DC5Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_DC60usize));
    let global_14 = read_u32(platform::rel(0x80B3_DC64usize));
    let global_15 = read_u32(platform::rel(0x80B3_DC68usize));
    let global_16 = read_u32(platform::rel(0x80B3_DC6Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_DC70usize));
    let global_18 = read_u32(platform::rel(0x80B3_DC74usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_5BE0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B3_DC6Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_0314u32), platform::rel(0x80B3_DCC0u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0320usize), local_44);
    write_u32(platform::rel(0x80B7_0324usize), local_48);
    write_u32(platform::rel(0x80B7_0328usize), local_4c);
    write_u32(platform::rel(0x80B7_032Cusize), local_38);
    write_u32(platform::rel(0x80B7_0330usize), local_3c);
    write_u32(platform::rel(0x80B7_0334usize), local_40);
    write_u32(platform::rel(0x80B7_0338usize), local_2c);
    write_u32(platform::rel(0x80B7_033Cusize), local_30);
    write_u32(platform::rel(0x80B7_0340usize), local_34);
    write_u32(platform::rel(0x80B7_0314usize), platform::rel(0x80B3_DCFCu32));
    write_u32(platform::rel(0x80B7_0344usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0314u32), platform::rel(0x80A3_5B70u32), platform::rel(0x80B7_0308u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B3_DC78usize));
    let global_20 = read_u32(platform::rel(0x80B3_DC7Cusize));
    let global_21 = read_u32(platform::rel(0x80B3_DC80usize));
    let global_22 = read_u32(platform::rel(0x80B3_DC84usize));
    let global_23 = read_u32(platform::rel(0x80B3_DC88usize));
    let global_24 = read_u32(platform::rel(0x80B3_DC8Cusize));
    let global_25 = read_u32(platform::rel(0x80B3_DC90usize));
    let global_26 = read_u32(platform::rel(0x80B3_DC94usize));
    let global_27 = read_u32(platform::rel(0x80B3_DC98usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_5BD0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B3_DC90u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_0354u32), platform::rel(0x80B3_DCE0u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0360usize), local_20);
    write_u32(platform::rel(0x80B7_0364usize), local_24);
    write_u32(platform::rel(0x80B7_0368usize), local_28);
    write_u32(platform::rel(0x80B7_036Cusize), local_14);
    write_u32(platform::rel(0x80B7_0370usize), local_18);
    write_u32(platform::rel(0x80B7_0374usize), local_1c);
    write_u32(platform::rel(0x80B7_0378usize), local_8);
    write_u32(platform::rel(0x80B7_037Cusize), local_c);
    write_u32(platform::rel(0x80B7_0380usize), local_10);
    write_u32(platform::rel(0x80B7_0354usize), platform::rel(0x80B3_DCFCu32));
    write_u32(platform::rel(0x80B7_0384usize), result_6);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_0354u32), platform::rel(0x80A3_5B70u32), platform::rel(0x80B7_0348u32), local_c, local_8, local_1c, local_18, local_14);
    result_8
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35BF0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a35cd0_80a35bf0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A3_5CD0usize), field_30);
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
/// - Address: `0x80A35E40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a35e40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A35FC0` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_80a360d0_80a35fc0(this: usize) -> u32 {
    call1(platform::rel(0x80A3_60D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_C158usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global_2 = read_f32(platform::rel(0x80B2_C160usize));
    let global_3 = read_f32(platform::rel(0x80B2_C15Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_C164usize));
    write_u8(this + 0x348, result_2 as u8);
    write_u8(this + 0x86C, result_2 as u8);
    write_f32(this + 0xB4, global_3);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_C100u32), 0, platform::rel(0x80B2_C110u32), global_2, global_3);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_C11Cu32));
    let global_5 = read_f32(platform::rel(0x80B2_C168usize));
    let global_6 = read_f32(platform::rel(0x80B2_C160usize));
    let global_7 = read_f32(platform::rel(0x80B2_C164usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u8(this + 0x36D, 2);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_5);
    write_f32(this + 0x5CC, field_ac);
    write_f32(this + 0x5D0, field_b0);
    write_f32(this + 0x5D4, field_b4);
    write_u8(this + 0x864, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_0398u32), 2, field_b0, field_ac, global_5, global_7, global_6);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A361C0` (`d_enemiesNP`), 452 bytes.
pub unsafe fn step_through_80064f50_80a361c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A36210` (`d_enemiesNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80a36210(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80B2_C160usize));
    let global_2 = read_f32(platform::rel(0x80B2_C16Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80B2_C160usize));
    let global_4 = read_f32(platform::rel(0x80B2_C170usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_12
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A36350` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a36350(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80A36210`.
///
/// # Original (untabled)
/// - Address: `0x80A36380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a36210_80a36380(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A3_6210usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A36390` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_80a36390(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_584 = read_u32(this + 0x584) as usize;
        let method_2 = read_u32(object_584 + 0x10) as usize;
        call1(method_2, (this + 0x584) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Calls `0x800954A0`.
///
/// # Original (untabled)
/// - Address: `0x80A36400` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_800954a0_80a36400(this: usize) -> u32 {
    let result = call1(0x8009_54A0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_5bc = read_u32(this + 0x5BC);
        chosen = field_5bc.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A36700` (`d_enemiesNP`), 432 bytes.
pub unsafe fn step_through_virtual_80a36700(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_4, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_6 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_6, result, platform::rel(0x80B7_03D8u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(arg4 + 0x60) as usize;
        let method_5 = read_u32(object_60 + 0x6C) as usize;
        let result_3 = call1(method_5, arg4 as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let field_0 = u32::from(read_u8(result_3 as usize));
        let method_3 = read_u32(object_60_2 + 0x208) as usize;
        call2(method_3, this as u32, (arg4 + 0xAC) as u32);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_3 + 0x210) as usize;
        call3(method_2, this as u32, (arg4 + 0xAC) as u32, field_0);
        let global = read_u32(platform::rel(0x80B2_C180usize));
        let global_2 = read_u32(platform::rel(0x80B2_C188usize));
        write_u32(stack + 8, global_2);
        let global_3 = read_u32(platform::rel(0x80B2_C18Cusize));
        write_u32(stack + 0xC, global_3);
        let global_4 = read_u32(platform::rel(0x80B2_C190usize));
        let global_5 = read_u32(platform::rel(0x80B2_C194usize));
        let global_6 = read_u32(platform::rel(0x80B2_C198usize));
        let global_7 = read_u32(platform::rel(0x80B2_C184usize));
        let global_8 = read_u32(platform::rel(0x80B2_C19Cusize));
        write_u32(stack + 0x1C, global_8);
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_e8 = read_f32(this + 0xE8);
        write_u32(stack, global);
        let field_ec = read_f32(this + 0xEC);
        write_u32(stack + 4, global_7);
        let local_10 = read_f32(stack + 8);
        let local_14 = read_f32(stack + 0xC);
        write_u32(stack + 0x10, global_4);
        write_u32(stack + 0x14, global_5);
        write_u32(stack + 0x18, global_6);
        write_f32(stack, field_e8);
        write_f32(stack + 4, field_ec);
        write_u8(stack + 0x1C, field_348 as u8);
        write_u8(stack + 0x1D, field_0 as u8);
        write_u8(this + 0x432, 1);
        write_f32(this + 0x414, field_e8);
        write_f32(this + 0x418, field_ec);
        write_f32(this + 0x41C, local_10);
        write_f32(this + 0x420, local_14);
        write_u32(this + 0x424, global_4);
        write_u32(this + 0x428, global_5);
        write_u32(this + 0x42C, global_6);
        write_u8(this + 0x430, field_348 as u8);
        write_u8(this + 0x431, field_0 as u8);
        chosen = field_348;
    } else {
        let field_ac = read_f32(arg4 + 0xAC);
        let field_ac_2 = read_f32(this + 0xAC);
        if field_ac < field_ac_2 {
            let global_9 = read_f32(platform::rel(0x80B2_C1A0usize));
            write_f32(this + 0xE8, global_9);
        } else {
            let global_10 = read_f32(platform::rel(0x80B2_C1A4usize));
            write_f32(this + 0xE8, global_10);
        }
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_4 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result_6 = method_call(this as u32, 0x8035_8044, field_ac);
        chosen = result_6;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A36AF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a36af0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A36B00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a36b00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A36C00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a36c00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A36F20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a36f20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A370C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a370c0() {
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80A37200` (`d_enemiesNP`), 132 bytes.
pub unsafe fn call_801680e0_80a37200(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_C154usize));
    let field_7f4d3ec0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_C140u32))) as usize);
    write_f32(this + 0xE8, field_7f4d3ec0);
    let global_2 = read_f32(platform::rel(0x80B2_C1B8usize));
    write_f32(platform::rel(0x80B3_DD78usize), global);
    let global_3 = read_f32(platform::rel(0x80B2_C1B4usize));
    write_f32(platform::rel(0x80B3_DD7Cusize), -global);
    let field_7f4c2288 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_DD78u32))) as usize);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xF4, field_7f4c2288);
    write_f32(this + 0x11C, global_2);
    write_f32(this + 0x5D8, field_ac);
    write_f32(this + 0x5DC, field_b0);
    write_f32(this + 0x5E0, field_b4);
    write_u8(this + 0x878, 0);
    write_u32(this + 0x5C0, 0xA);
    write_u8(this + 0x879, 1);
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, 0xA, 0, platform::rel(0x80B3_DD78u32), field_348 << 2, platform::rel(0x80B2_C100u32), global_3, field_b0, field_ac, global_2, field_7f4c2288);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A37290` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a37290() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A37550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a37550() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A376F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a376f0() {
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80A37800` (`d_enemiesNP`), 16 bytes.
pub unsafe fn reset_360_80a37800(this: usize) {
    write_u32(this + 0x360, 1);
    write_u8(this + 0x854, 1);
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A37810` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80a37810(this: usize) {
    let global = read_f32(platform::rel(0x80B2_C160usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A37E50` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_8023a0b0_80a37e50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B3_DE20u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_C158usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_C160usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
    let result_5 = call1(0x800A_1470, this as u32);
    let field_414 = read_f32(this + 0x414);
    let global_3 = read_f32(platform::rel(0x80B2_C1F8usize));
    let global_4 = read_f32(platform::rel(0x80B2_C160usize));
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    result_5
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80A37EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80a37ef0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A37F00` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80a37f00(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A37F50` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_8023a0b0_80a37f50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B3_DE20u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B2_C158usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B2_C160usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_2);
    let field_414 = read_f32(this + 0x414);
    let global_3 = read_f32(platform::rel(0x80B2_C1F8usize));
    let global_4 = read_f32(platform::rel(0x80B2_C160usize));
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    let method_call = platform::guest_fn!(0x800A_16A0, fn(u32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, global_3, field_414);
    result_5
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A37FF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a37ff0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A38000` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80a38000(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A380C0` (`d_enemiesNP`), 376 bytes.
pub unsafe fn step_through_800b8700_80a380c0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let object_870 = read_u32(this + 0x870) as usize;
    let vtable = read_u32(object_870) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call2(method, object_870 as u32, platform::rel(0x80B7_0418u32));
    if result != 0 {
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_C1A0usize));
        let field_b4 = read_f32(this + 0xB4);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 0xC, field_ac);
        write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global)));
        write_f32(stack + 0x14, field_b4);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_C158usize));
        let field_b4_2 = read_f32(this + 0xB4);
        let field_b0_2 = read_f32(this + 0xB0);
        let global_3 = read_f32(platform::rel(0x80B2_C1F8usize));
        let field_ac_2 = read_f32(this + 0xAC);
        write_f32(stack + 0xC, field_ac_2);
        write_f32(stack + 0x10, fsubs(f64::from(field_b0_2), f64::from(global_3)));
        write_f32(stack + 0x14, fadds(f64::from(global_2), f64::from(field_b4_2)));
    }
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_C200usize));
    write_u32(stack + 0x28, 0);
    let global_5 = read_f32(platform::rel(0x80B2_C1C4usize));
    write_u32(stack + 0x2C, 0);
    let global_6 = read_f32(platform::rel(0x80B2_C204usize));
    write_u32(stack + 0x30, 0);
    let local_14 = read_f32(stack + 0xC);
    write_u32(stack + 0x20, 0);
    let local_18 = read_f32(stack + 0x10);
    write_u32(stack + 0x24, 0);
    let local_1c = read_f32(stack + 0x14);
    write_u32(stack + 0x34, 0);
    let global_7 = read_f32(platform::rel(0x80B2_C160usize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack, global_4);
    write_f32(stack + 4, global_5);
    write_f32(stack + 8, global_6);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack + 0x28, global_4);
    write_f32(stack + 0x2C, global_5);
    write_f32(stack + 0x30, global_6);
    write_f32(stack + 0x34, global_7);
    write_f32(stack + 0x38, global_7);
    write_f32(stack + 0x3C, global_7);
    write_f32(stack + 0x40, global_7);
    write_f32(stack + 0x44, global_7);
    write_f32(stack + 0x48, global_7);
    write_f32(stack + 0x4C, global_7);
    write_f32(stack + 0x50, global_7);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, global_6, global_5, global_4, local_1c, local_18, local_14);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A382E0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80168fe0_80a382e0(this: usize) -> u32 {
    let object_870 = read_u32(this + 0x870) as usize;
    let vtable = read_u32(object_870) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call2(method, object_870 as u32, platform::rel(0x80B7_0418u32));
    let chosen: u32;
    if result != 0 {
        let global = read_f32(platform::rel(0x80B2_C160usize));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x584) as u32, global);
        chosen = result_2;
    } else {
        let result_3 = call1(0x800A_8150, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A38350` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80168fe0_80a38350(this: usize) -> u32 {
    let object_870 = read_u32(this + 0x870) as usize;
    let vtable = read_u32(object_870) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call2(method, object_870 as u32, platform::rel(0x80B7_0418u32));
    let chosen: u32;
    if result != 0 {
        let field_874 = read_f32(this + 0x874);
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x584) as u32, field_874);
        chosen = result_2;
    } else {
        let result_3 = call1(0x800A_8160, this as u32);
        chosen = result_3;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A383C0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_8016d4b0_80a383c0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x70C) as u32) != 0 {
            if ((this + 0x70C) as u32) != 0 {
                write_u32(this + 0x70C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x70C) as u32, 0x8032_9958);
                if ((this + 0x70C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x70C) as u32, 0);
                }
            }
        }
        if ((this + 0x5E4) as u32) != 0 {
            if ((this + 0x5E4) as u32) != 0 {
                write_u32(this + 0x5E4, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5E4) as u32, 0x8032_9958);
                if ((this + 0x5E4) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5E4) as u32, 0);
                }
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

/// Runs 22 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A384C0` (`d_enemiesNP`), 1996 bytes.
pub unsafe fn step_through_8015f7c0_80a384c0() -> u32 {
    // The original's frame of 0x190 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 98]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_E0D8usize));
    let global_2 = read_u32(platform::rel(0x80B3_E0DCusize));
    let global_3 = read_u32(platform::rel(0x80B3_E0E0usize));
    let global_4 = read_u32(platform::rel(0x80B3_E0E4usize));
    let global_5 = read_u32(platform::rel(0x80B3_E0E8usize));
    let global_6 = read_u32(platform::rel(0x80B3_E0ECusize));
    let global_7 = read_u32(platform::rel(0x80B3_E0F0usize));
    let global_8 = read_u32(platform::rel(0x80B3_E0F4usize));
    let global_9 = read_u32(platform::rel(0x80B3_E0F8usize));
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
    method_call(platform::rel(0x80B7_0398u32), platform::rel(0x80B3_E240u32), platform::rel(0x80B3_E0F0u32), global_8, global_7, global_6, global_5, global_4);
    let local_164 = read_u32(stack + 0x15C);
    let local_168 = read_u32(stack + 0x160);
    let local_16c = read_u32(stack + 0x164);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_160 = read_u32(stack + 0x158);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    let local_154 = read_u32(stack + 0x14C);
    write_u32(platform::rel(0x80B7_0398usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_03A4usize), local_164);
    write_u32(platform::rel(0x80B7_03A8usize), local_168);
    write_u32(platform::rel(0x80B7_03ACusize), local_16c);
    write_u32(platform::rel(0x80B7_03B0usize), local_158);
    write_u32(platform::rel(0x80B7_03B4usize), local_15c);
    write_u32(platform::rel(0x80B7_03B8usize), local_160);
    write_u32(platform::rel(0x80B7_03BCusize), local_14c);
    write_u32(platform::rel(0x80B7_03C0usize), local_150);
    write_u32(platform::rel(0x80B7_03C4usize), local_154);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0398u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0388u32), local_150, local_14c, local_160, local_15c, local_158);
    let global_10 = read_u32(platform::rel(0x80B3_E0FCusize));
    let global_11 = read_u32(platform::rel(0x80B3_E100usize));
    let global_12 = read_u32(platform::rel(0x80B3_E104usize));
    let global_13 = read_u32(platform::rel(0x80B3_E108usize));
    let global_14 = read_u32(platform::rel(0x80B3_E10Cusize));
    let global_15 = read_u32(platform::rel(0x80B3_E110usize));
    let global_16 = read_u32(platform::rel(0x80B3_E114usize));
    let global_17 = read_u32(platform::rel(0x80B3_E118usize));
    let global_18 = read_u32(platform::rel(0x80B3_E11Cusize));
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
    method_call(platform::rel(0x80B7_03D8u32), platform::rel(0x80B3_E25Cu32), platform::rel(0x80B3_E114u32), global_17, global_16, global_15, global_14, global_13);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B7_03D8usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_03E4usize), local_140);
    write_u32(platform::rel(0x80B7_03E8usize), local_144);
    write_u32(platform::rel(0x80B7_03ECusize), local_148);
    write_u32(platform::rel(0x80B7_03F0usize), local_134);
    write_u32(platform::rel(0x80B7_03F4usize), local_138);
    write_u32(platform::rel(0x80B7_03F8usize), local_13c);
    write_u32(platform::rel(0x80B7_03FCusize), local_128);
    write_u32(platform::rel(0x80B7_0400usize), local_12c);
    write_u32(platform::rel(0x80B7_0404usize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_03D8u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_03C8u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_19 = read_u32(platform::rel(0x80B3_E120usize));
    let global_20 = read_u32(platform::rel(0x80B3_E124usize));
    let global_21 = read_u32(platform::rel(0x80B3_E128usize));
    let global_22 = read_u32(platform::rel(0x80B3_E12Cusize));
    let global_23 = read_u32(platform::rel(0x80B3_E130usize));
    let global_24 = read_u32(platform::rel(0x80B3_E134usize));
    let global_25 = read_u32(platform::rel(0x80B3_E138usize));
    let global_26 = read_u32(platform::rel(0x80B3_E13Cusize));
    let global_27 = read_u32(platform::rel(0x80B3_E140usize));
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
    method_call(platform::rel(0x80B7_0418u32), platform::rel(0x80B3_E280u32), platform::rel(0x80B3_E138u32), global_26, global_25, global_24, global_23, global_22);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_0418usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_0424usize), local_11c);
    write_u32(platform::rel(0x80B7_0428usize), local_120);
    write_u32(platform::rel(0x80B7_042Cusize), local_124);
    write_u32(platform::rel(0x80B7_0430usize), local_110);
    write_u32(platform::rel(0x80B7_0434usize), local_114);
    write_u32(platform::rel(0x80B7_0438usize), local_118);
    write_u32(platform::rel(0x80B7_043Cusize), local_104);
    write_u32(platform::rel(0x80B7_0440usize), local_108);
    write_u32(platform::rel(0x80B7_0444usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0418u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0408u32), local_108, local_104, local_118, local_114, local_110);
    let global_28 = read_u32(platform::rel(0x80B3_E144usize));
    let global_29 = read_u32(platform::rel(0x80B3_E148usize));
    let global_30 = read_u32(platform::rel(0x80B3_E14Cusize));
    let global_31 = read_u32(platform::rel(0x80B3_E150usize));
    let global_32 = read_u32(platform::rel(0x80B3_E154usize));
    let global_33 = read_u32(platform::rel(0x80B3_E158usize));
    let global_34 = read_u32(platform::rel(0x80B3_E15Cusize));
    let global_35 = read_u32(platform::rel(0x80B3_E160usize));
    let global_36 = read_u32(platform::rel(0x80B3_E164usize));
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
    method_call(platform::rel(0x80B7_0458u32), platform::rel(0x80B3_E2A0u32), platform::rel(0x80B3_E15Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_0458usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_0464usize), local_f8);
    write_u32(platform::rel(0x80B7_0468usize), local_fc);
    write_u32(platform::rel(0x80B7_046Cusize), local_100);
    write_u32(platform::rel(0x80B7_0470usize), local_ec);
    write_u32(platform::rel(0x80B7_0474usize), local_f0);
    write_u32(platform::rel(0x80B7_0478usize), local_f4);
    write_u32(platform::rel(0x80B7_047Cusize), local_e0);
    write_u32(platform::rel(0x80B7_0480usize), local_e4);
    write_u32(platform::rel(0x80B7_0484usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0458u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0448u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_37 = read_u32(platform::rel(0x80B3_E168usize));
    let global_38 = read_u32(platform::rel(0x80B3_E16Cusize));
    let global_39 = read_u32(platform::rel(0x80B3_E170usize));
    let global_40 = read_u32(platform::rel(0x80B3_E174usize));
    let global_41 = read_u32(platform::rel(0x80B3_E178usize));
    let global_42 = read_u32(platform::rel(0x80B3_E17Cusize));
    let global_43 = read_u32(platform::rel(0x80B3_E180usize));
    let global_44 = read_u32(platform::rel(0x80B3_E184usize));
    let global_45 = read_u32(platform::rel(0x80B3_E188usize));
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
    method_call(platform::rel(0x80B7_0498u32), platform::rel(0x80B3_E2C0u32), platform::rel(0x80B3_E180u32), global_44, global_43, global_42, global_41, global_40);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_0498usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_04A4usize), local_d4);
    write_u32(platform::rel(0x80B7_04A8usize), local_d8);
    write_u32(platform::rel(0x80B7_04ACusize), local_dc);
    write_u32(platform::rel(0x80B7_04B0usize), local_c8);
    write_u32(platform::rel(0x80B7_04B4usize), local_cc);
    write_u32(platform::rel(0x80B7_04B8usize), local_d0);
    write_u32(platform::rel(0x80B7_04BCusize), local_bc);
    write_u32(platform::rel(0x80B7_04C0usize), local_c0);
    write_u32(platform::rel(0x80B7_04C4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0498u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0488u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_46 = read_u32(platform::rel(0x80B3_E18Cusize));
    let global_47 = read_u32(platform::rel(0x80B3_E190usize));
    let global_48 = read_u32(platform::rel(0x80B3_E194usize));
    let global_49 = read_u32(platform::rel(0x80B3_E198usize));
    let global_50 = read_u32(platform::rel(0x80B3_E19Cusize));
    let global_51 = read_u32(platform::rel(0x80B3_E1A0usize));
    let global_52 = read_u32(platform::rel(0x80B3_E1A4usize));
    let global_53 = read_u32(platform::rel(0x80B3_E1A8usize));
    let global_54 = read_u32(platform::rel(0x80B3_E1ACusize));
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
    method_call(platform::rel(0x80B7_04D8u32), platform::rel(0x80B3_E2DCu32), platform::rel(0x80B3_E1A4u32), global_53, global_52, global_51, global_50, global_49);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_04D8usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_04E4usize), local_b0);
    write_u32(platform::rel(0x80B7_04E8usize), local_b4);
    write_u32(platform::rel(0x80B7_04ECusize), local_b8);
    write_u32(platform::rel(0x80B7_04F0usize), local_a4);
    write_u32(platform::rel(0x80B7_04F4usize), local_a8);
    write_u32(platform::rel(0x80B7_04F8usize), local_ac);
    write_u32(platform::rel(0x80B7_04FCusize), local_98);
    write_u32(platform::rel(0x80B7_0500usize), local_9c);
    write_u32(platform::rel(0x80B7_0504usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_04D8u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_04C8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_55 = read_u32(platform::rel(0x80B3_E1B0usize));
    let global_56 = read_u32(platform::rel(0x80B3_E1B4usize));
    let global_57 = read_u32(platform::rel(0x80B3_E1B8usize));
    let global_58 = read_u32(platform::rel(0x80B3_E1BCusize));
    let global_59 = read_u32(platform::rel(0x80B3_E1C0usize));
    let global_60 = read_u32(platform::rel(0x80B3_E1C4usize));
    let global_61 = read_u32(platform::rel(0x80B3_E1C8usize));
    let global_62 = read_u32(platform::rel(0x80B3_E1CCusize));
    let global_63 = read_u32(platform::rel(0x80B3_E1D0usize));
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
    method_call(platform::rel(0x80B7_0518u32), platform::rel(0x80B3_E2FCu32), platform::rel(0x80B3_E1C8u32), global_62, global_61, global_60, global_59, global_58);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_0518usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_0524usize), local_8c);
    write_u32(platform::rel(0x80B7_0528usize), local_90);
    write_u32(platform::rel(0x80B7_052Cusize), local_94);
    write_u32(platform::rel(0x80B7_0530usize), local_80);
    write_u32(platform::rel(0x80B7_0534usize), local_84);
    write_u32(platform::rel(0x80B7_0538usize), local_88);
    write_u32(platform::rel(0x80B7_053Cusize), local_74);
    write_u32(platform::rel(0x80B7_0540usize), local_78);
    write_u32(platform::rel(0x80B7_0544usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0518u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0508u32), local_78, local_74, local_88, local_84, local_80);
    let global_64 = read_u32(platform::rel(0x80B3_E1D4usize));
    let global_65 = read_u32(platform::rel(0x80B3_E1D8usize));
    let global_66 = read_u32(platform::rel(0x80B3_E1DCusize));
    let global_67 = read_u32(platform::rel(0x80B3_E1E0usize));
    let global_68 = read_u32(platform::rel(0x80B3_E1E4usize));
    let global_69 = read_u32(platform::rel(0x80B3_E1E8usize));
    let global_70 = read_u32(platform::rel(0x80B3_E1ECusize));
    let global_71 = read_u32(platform::rel(0x80B3_E1F0usize));
    let global_72 = read_u32(platform::rel(0x80B3_E1F4usize));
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
    method_call(platform::rel(0x80B7_0558u32), platform::rel(0x80B3_E320u32), platform::rel(0x80B3_E1ECu32), global_71, global_70, global_69, global_68, global_67);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_0558usize), platform::rel(0x80B3_E3B4u32));
    write_u32(platform::rel(0x80B7_0564usize), local_68);
    write_u32(platform::rel(0x80B7_0568usize), local_6c);
    write_u32(platform::rel(0x80B7_056Cusize), local_70);
    write_u32(platform::rel(0x80B7_0570usize), local_5c);
    write_u32(platform::rel(0x80B7_0574usize), local_60);
    write_u32(platform::rel(0x80B7_0578usize), local_64);
    write_u32(platform::rel(0x80B7_057Cusize), local_50);
    write_u32(platform::rel(0x80B7_0580usize), local_54);
    write_u32(platform::rel(0x80B7_0584usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0558u32), platform::rel(0x80A3_8C90u32), platform::rel(0x80B7_0548u32), local_54, local_50, local_64, local_60, local_5c);
    let global_73 = read_u32(platform::rel(0x80B3_E1F8usize));
    let global_74 = read_u32(platform::rel(0x80B3_E1FCusize));
    let global_75 = read_u32(platform::rel(0x80B3_E200usize));
    let global_76 = read_u32(platform::rel(0x80B3_E204usize));
    let global_77 = read_u32(platform::rel(0x80B3_E208usize));
    let global_78 = read_u32(platform::rel(0x80B3_E20Cusize));
    let global_79 = read_u32(platform::rel(0x80B3_E210usize));
    let global_80 = read_u32(platform::rel(0x80B3_E214usize));
    let global_81 = read_u32(platform::rel(0x80B3_E218usize));
    write_u32(stack + 0x24, global_73);
    write_u32(stack + 0x28, global_74);
    write_u32(stack + 0x2C, global_75);
    write_u32(stack + 0x30, global_76);
    write_u32(stack + 0x34, global_77);
    write_u32(stack + 0x38, global_78);
    write_u32(stack + 0x3C, global_79);
    write_u32(stack + 0x40, global_80);
    write_u32(stack + 0x44, global_81);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_8D60usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_17 = method_call(platform::rel(0x80B3_E210u32), global_80, global_79, global_78, global_77, global_76, global_75, global_74);
    call2(0x8015_F7C0, platform::rel(0x80B7_0594u32), platform::rel(0x80B3_E340u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_05A0usize), local_44);
    write_u32(platform::rel(0x80B7_05A4usize), local_48);
    write_u32(platform::rel(0x80B7_05A8usize), local_4c);
    write_u32(platform::rel(0x80B7_05ACusize), local_38);
    write_u32(platform::rel(0x80B7_05B0usize), local_3c);
    write_u32(platform::rel(0x80B7_05B4usize), local_40);
    write_u32(platform::rel(0x80B7_05B8usize), local_2c);
    write_u32(platform::rel(0x80B7_05BCusize), local_30);
    write_u32(platform::rel(0x80B7_05C0usize), local_34);
    write_u32(platform::rel(0x80B7_0594usize), platform::rel(0x80B3_E380u32));
    write_u32(platform::rel(0x80B7_05C4usize), result_17);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0594u32), platform::rel(0x80A3_8CF0u32), platform::rel(0x80B7_0588u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_82 = read_u32(platform::rel(0x80B3_E21Cusize));
    let global_83 = read_u32(platform::rel(0x80B3_E220usize));
    let global_84 = read_u32(platform::rel(0x80B3_E224usize));
    let global_85 = read_u32(platform::rel(0x80B3_E228usize));
    let global_86 = read_u32(platform::rel(0x80B3_E22Cusize));
    let global_87 = read_u32(platform::rel(0x80B3_E230usize));
    let global_88 = read_u32(platform::rel(0x80B3_E234usize));
    let global_89 = read_u32(platform::rel(0x80B3_E238usize));
    let global_90 = read_u32(platform::rel(0x80B3_E23Cusize));
    write_u32(stack, global_82);
    write_u32(stack + 4, global_83);
    write_u32(stack + 8, global_84);
    write_u32(stack + 0xC, global_85);
    write_u32(stack + 0x10, global_86);
    write_u32(stack + 0x14, global_87);
    write_u32(stack + 0x18, global_88);
    write_u32(stack + 0x1C, global_89);
    write_u32(stack + 0x20, global_90);
    let method_call = platform::guest_fn!(platform::rel(0x80A3_8D50usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B3_E234u32), global_89, global_88, global_87, global_86, global_85, global_84, global_83);
    call2(0x8015_F7C0, platform::rel(0x80B7_05D4u32), platform::rel(0x80B3_E360u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_05E0usize), local_20);
    write_u32(platform::rel(0x80B7_05E4usize), local_24);
    write_u32(platform::rel(0x80B7_05E8usize), local_28);
    write_u32(platform::rel(0x80B7_05ECusize), local_14);
    write_u32(platform::rel(0x80B7_05F0usize), local_18);
    write_u32(platform::rel(0x80B7_05F4usize), local_1c);
    write_u32(platform::rel(0x80B7_05F8usize), local_8);
    write_u32(platform::rel(0x80B7_05FCusize), local_c);
    write_u32(platform::rel(0x80B7_0600usize), local_10);
    write_u32(platform::rel(0x80B7_05D4usize), platform::rel(0x80B3_E380u32));
    write_u32(platform::rel(0x80B7_0604usize), result_20);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_22 = method_call(platform::rel(0x80B7_05D4u32), platform::rel(0x80A3_8CF0u32), platform::rel(0x80B7_05C8u32), local_c, local_8, local_1c, local_18, local_14);
    result_22
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A38D70` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a38e50_80a38d70(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A3_8E50usize), field_30);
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
/// - Address: `0x80A38FC0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a38fc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A39220` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80a39220(this: usize) -> u32 {
    let field_620 = read_u32(this + 0x620);
    if field_620 != 0 {
        write_u32(this + 0x620, field_620.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call2(method_2, (this + 0x394) as u32, field_620);
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0xC) as usize;
    call1(method, (this + 0x5B0) as u32);
    write_u8(this + 0x62C, 0xFF);
    write_u8(this + 0x62D, 0xFF);
    write_u8(this + 0x62E, 0xFF);
    write_u8(this + 0x62F, 0xFF);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A392A0` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_80064af0_80a392a0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_C280usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_C280usize) + 4)));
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
    let field_628 = read_u16(this + 0x628) as i16 as u32;
    write_u32(stack + 0x20, 0x4330_0000);
    write_u16(stack + 0x10, field_104.wrapping_add(field_628) as u16);
    let field_61c = read_u32(this + 0x61C);
    write_u32(stack + 0x24, field_61c ^ 0x8000_0000);
    let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    write_f32(stack + 0x14, fadds(f64::from(field_ac), f64::from(fsubs(local_28, global))));
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((stack + 0x14) as u32, (stack + 0xC) as u32, 1, field_628, field_104, global as f32, field_b0, field_ac);
    let local_20 = read_f32(stack + 0x18);
    let global_2 = read_f32(platform::rel(0x80B2_C27Cusize));
    let local_24 = read_f32(stack + 0x1C);
    let local_1c = read_f32(stack + 0x14);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_1c, fadds(f64::from(global_2), f64::from(local_20)), local_24);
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

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80A393E0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80a393e0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x5B0));
    1
}

/// Stores 9 fields, starting at `+0x620`.
///
/// # Original (untabled)
/// - Address: `0x80A39600` (`d_enemiesNP`), 56 bytes.
pub unsafe fn copy_into_620_80a39600(this: usize) {
    let global = read_f32(platform::rel(0x80B2_C26Cusize));
    write_u32(this + 0x620, 0x5A);
    write_u32(this + 0x61C, 0);
    write_f32(this + 0x114, global);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global);
    write_f32(this + 0xFC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A39640` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a39640() {
}

/// Stores to `+0xF8`.
///
/// # Original (untabled)
/// - Address: `0x80A39790` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_f8_80a39790(this: usize) {
    let global = read_f32(platform::rel(0x80B2_C294usize));
    write_f32(this + 0xF8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A397A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a397a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A398A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a398a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A398B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a398b0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A39950` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_800dae00_80a39950(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5B0) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x5B0), 0);
        }
        call2(0x8016_6A70, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80A39CC0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a39cc0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A39D50` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a39d50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A39F20` (`d_enemiesNP`), 224 bytes.
pub unsafe fn destroy_80a39f20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x565C), platform::rel(0x80A0_0200u32), 0xC, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x3EEC), platform::rel(0x80A0_0200u32), 0xC, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x1FAC), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x17DC), platform::rel(0x80A2_2AE0u32), 4, 0x1F4);
        call4(0x802D_CA98, arg3.wrapping_add(0x6C), platform::rel(0x80A0_0240u32), 8, 0x1F4);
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
/// - Address: `0x80A3CA00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a3ca00(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80008C50`.
///
/// # Original (untabled)
/// - Address: `0x80A3CBA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80008c50_80a3cba0(arg3: u32) -> u32 {
    let result = call1(0x8000_8C50, arg3);
    result
}

/// Calls `0x80008C50`.
///
/// # Original (untabled)
/// - Address: `0x80A3CBB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80008c50_80a3cbb0(arg3: u32) -> u32 {
    let result = call1(0x8000_8C50, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A3CBC0` (`d_enemiesNP`), 296 bytes.
pub unsafe fn create_80a3cbc0() -> u32 {
    let result = call1(0x8016_28C0, 0x1C30);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_EBA8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_EBA8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x544) as usize, platform::rel(0x80B3_EE28u32));
        call5(0x802D_C9A0, result.wrapping_add(0x5B0), platform::rel(0x80A2_FC30u32), platform::rel(0x80A0_0240u32), 8, 0x4B);
        call5(0x802D_C9A0, result.wrapping_add(0x934), platform::rel(0x80A2_FC40u32), platform::rel(0x80A2_2AE0u32), 4, 0x4B);
        call5(0x802D_C9A0, result.wrapping_add(0xA60), platform::rel(0x80A2_FC40u32), platform::rel(0x80A2_2AE0u32), 4, 0x4B);
        call5(0x802D_C9A0, result.wrapping_add(0xF10), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 0x4B);
        call5(0x802D_C9A0, result.wrapping_add(0x1294), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 0x4B);
        call5(0x802D_C9A0, result.wrapping_add(0x189C), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 0x4B);
        write_u32(result.wrapping_add(0x1C20) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A3CCF0` (`d_enemiesNP`), 224 bytes.
pub unsafe fn destroy_80a3ccf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xD50), platform::rel(0x80A0_0200u32), 0xC, 0x4B);
        call4(0x802D_CA98, arg3.wrapping_add(0x9CC), platform::rel(0x80A0_0200u32), 0xC, 0x4B);
        call4(0x802D_CA98, arg3.wrapping_add(0x51C), platform::rel(0x80A2_2AE0u32), 4, 0x4B);
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), platform::rel(0x80A2_2AE0u32), 4, 0x4B);
        call4(0x802D_CA98, arg3.wrapping_add(0x6C), platform::rel(0x80A0_0240u32), 8, 0x4B);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A3CED0` (`d_enemiesNP`), 3204 bytes.
pub unsafe fn step_through_800690c0_80a3ced0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(platform::rel(0x80B2_C460usize));
    write_u8(this + 0x176C, field_4 as u8);
    write_f32(this + 0x1C24, global_2);
    write_u32(this + 0x1768, 0);
    let global_3 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_3.wrapping_add(4), platform::rel(0x80B3_EB78u32), platform::rel(0x80B3_EB64u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9F20, (this + 0x540) as u32, platform::rel(0x80B3_EB84u32));
    let result_4 = call2(0x8023_9F20, (this + 0x540) as u32, platform::rel(0x80B3_EB90u32));
    let result_5 = call2(0x8023_9F20, (this + 0x540) as u32, platform::rel(0x80B3_EB9Cu32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_4);
    write_u32(stack + 8, result_3);
    call7(0x8000_9220, (this + 0x544) as u32, (stack + 8) as u32, (stack + 4) as u32, stack as u32, 0xFFFF_FFFF, 0x85, (this + 0x524) as u32);
    call1(0x8006_90E0, (this + 0x524) as u32);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_4 = read_u32(0x8042_9E98);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let field_2c = read_u32(global_4.wrapping_add(field_120e.wrapping_mul(0x3B0)).wrapping_add(0x2C) as usize);
    let chosen: u32;
    if field_2c != 0 {
        chosen = global_4.wrapping_add(field_120e.wrapping_mul(0x3B0));
    } else {
        chosen = 0;
    }
    let field_176c = u32::from(read_u8(this + 0x176C));
    call3(0x8008_E890, chosen, field_176c, (this + 0x1744) as u32);
    let global_5 = u32::from(read_u16(platform::rel(0x80B7_06D0usize)));
    write_u32(stack + 0x14, global_5);
    let global_6 = read_f32(platform::rel(0x80B2_C460usize));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_C468usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_C468usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let field_1744 = read_f32(this + 0x1744);
    let field_174c = read_f32(this + 0x174C);
    let global_8 = read_f32(platform::rel(0x80B2_C464usize));
    let field_1748 = read_f32(this + 0x1748);
    let field_1750 = read_f32(this + 0x1750);
    write_f32(this + 0xAC, fadds(f64::from(field_1744), f64::from(field_174c)));
    write_f32(this + 0x1754, global_6);
    write_f32(this + 0xB0, fsubs(f64::from(field_1748), f64::from(field_1750)));
    write_f32(this + 0x1758, global_6);
    write_f32(this + 0x175C, global_6);
    write_f32(this + 0x1760, global_6);
    write_f32(this + 0x1C28, fadds(f64::from(global_8), f64::from(fsubs(local_18, global_7))));
    write_u16(platform::rel(0x80B7_06D0usize), global_5.wrapping_add(0xA) as u16);
    if global_5.wrapping_add(0xA) & 0xFFFF > 0xC8 {
        write_u16(platform::rel(0x80B7_06D0usize), 0);
    }
    1
}

/// Calls `0x80A3D0A0`.
///
/// # Original (untabled)
/// - Address: `0x80A3DB50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a3d0a0_80a3db50(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A3_D0A0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A3DB60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a3db60(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80009400`.
///
/// # Original (untabled)
/// - Address: `0x80A3DD00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80009400_80a3dd00(arg3: u32) -> u32 {
    let result = call1(0x8000_9400, arg3);
    result
}

/// Calls `0x80009400`.
///
/// # Original (untabled)
/// - Address: `0x80A3DD10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80009400_80a3dd10(arg3: u32) -> u32 {
    let result = call1(0x8000_9400, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A3DD20` (`d_enemiesNP`), 364 bytes.
pub unsafe fn create_80a3dd20() -> u32 {
    let result = call1(0x8016_28C0, 0xAC8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_2D78);
        call2(0x8006_9020, result.wrapping_add(0x74C), 0x8030_2D78);
        write_u32(result.wrapping_add(0x768) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x76C));
        call1(0x8016_9CD0, result.wrapping_add(0x7AC));
        call1(0x8016_9CD0, result.wrapping_add(0x7EC));
        call1(0x8016_8D10, result.wrapping_add(0x82C));
        write_u32(result.wrapping_add(0x82C) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x864));
        write_u32(result.wrapping_add(0x864) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x89C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x8A0) as usize, 0);
        write_u32(result.wrapping_add(0x8A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x8A8));
        write_u32(result.wrapping_add(0x89C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x8C4) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_EED4u32));
        call2(0x8006_9020, result.wrapping_add(0x8D0), platform::rel(0x80B3_EED4u32));
        write_u32(result.wrapping_add(0x8EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x8F0));
        call1(0x8016_9CD0, result.wrapping_add(0x930));
        call1(0x8016_9CD0, result.wrapping_add(0x970));
        call1(0x8016_8D10, result.wrapping_add(0x9B0));
        write_u32(result.wrapping_add(0x9B0) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x9E8));
        write_u32(result.wrapping_add(0x9E8) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0xA20) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0xA24) as usize, 0);
        write_u32(result.wrapping_add(0xA28) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0xA2C));
        write_u32(result.wrapping_add(0xA20) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0xA48) as usize, 0);
        write_u32(result.wrapping_add(0xA4C) as usize, 0);
        write_u32(result.wrapping_add(0xA50) as usize, 0);
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A3F2F0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8007f950_80a3f2f0(this: usize) -> u32 {
    let field_a7c = read_u32(this + 0xA7C);
    if field_a7c != 0 {
        if field_a7c != 0xD {
            if field_a7c != 0x10 {
                call1(0x8007_F950, (this + 0x534) as u32);
                return 1;
            }
        }
    }
    let field_a4c = read_u32(this + 0xA4C);
    if field_a4c != 0 {
        let result_2 = call2(0x8007_8520, field_a4c, 0);
        call2(0x8001_4860, result_2, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A3F5E0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_slot_d4_80a3f5e0(this: usize, arg4: u32) -> u32 {
    if arg4 != 1 {
        return this as u32;
    }
    let field_714 = read_u32(this + 0x714);
    if field_714 != 0 {
        return this as u32;
    }
    let field_a7c = read_u32(this + 0xA7C);
    if field_a7c != 0 {
        return this as u32;
    }
    write_u16(this + 0x6A0, 0x3E);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_0728u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A3FB60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a3fb60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A3FB70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a3fb70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A3FCB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a3fcb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A3FEB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a3feb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A3FFE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a3ffe0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40210` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40210() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40480` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40480() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40490` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40490() {
}

/// Writes fixed values, starting at `+0x124`.
///
/// # Original (untabled)
/// - Address: `0x80A40500` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_124_80a40500(this: usize) {
    write_u8(this + 0x124, 1);
    write_u16(this + 0xA86, 0x20);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40520` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40520() {
}

/// Stores 7 fields, starting at `+0xA8A`.
///
/// # Original (untabled)
/// - Address: `0x80A405D0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn copy_into_a8a_80a405d0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_C53Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_E42Cusize));
    let global_3 = read_f32(platform::rel(0x80B2_E428usize));
    let global_4 = read_f32(platform::rel(0x80B2_E430usize));
    let global_5 = read_f32(platform::rel(0x80B2_E440usize));
    write_u16(this + 0xA8A, 0x1C);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xA70, global);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40620` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40620() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A407C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a407c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A409C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a409c0() {
}

/// Calls `0x80A409C0`.
///
/// # Original (untabled)
/// - Address: `0x80A40B90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a409c0_80a40b90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A4_09C0usize), arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80A40C40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_80a40c40(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40C50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40c50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40C60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40c60() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A40C70` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_e8_80a40c70(this: usize) {
    let global = read_f32(platform::rel(0x80B2_C53Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40c90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40D70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40d70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40D80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40d80() {
}

/// Calls `0x800A1B50`.
///
/// # Original (untabled)
/// - Address: `0x80A40F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b50_80a40f00(arg3: u32) -> u32 {
    let result = call1(0x800A_1B50, arg3);
    result
}

/// Calls `0x800A1B60`.
///
/// # Original (untabled)
/// - Address: `0x80A40F10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b60_80a40f10(arg3: u32) -> u32 {
    let result = call1(0x800A_1B60, arg3);
    result
}

/// Calls `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80A40F20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80064d10_80a40f20(arg3: u32) -> u32 {
    let result = call2(0x8006_4D10, arg3, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40FC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40fc0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A40FD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a40fd0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A40FE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a40fe0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A40FF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a40ff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A41000` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a41000() {
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A41010` (`d_enemiesNP`), 368 bytes.
pub unsafe fn step_through_80161800_80a41010(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xA4C) as u32) != 0 {
            let field_a4c = read_u32(this + 0xA4C);
            if field_a4c != 0 {
                let chosen: u32;
                if field_a4c.wrapping_add(0x64) != 0 {
                    chosen = field_a4c;
                } else {
                    chosen = field_a4c.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_a4c.wrapping_add(0x64), (this + 0xA4C) as u32, chosen);
            }
        }
        call2(0x8016_76A0, (this + 0xA20) as u32, 0xFFFF_FFFF);
        if ((this + 0x9E8) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x9E8) as u32, 0);
        }
        if ((this + 0x9B0) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x9B0) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x970) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x930) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
            if ((this + 0x864) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x864) as u32, 0);
            }
            if ((this + 0x82C) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x82C) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                    call2(0x8009_5130, this as u32, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A41EA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a41f80_80a41ea0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_1F80usize), field_30);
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
/// - Address: `0x80A420F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a420f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A42540` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8007f950_80a42540(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x534) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result_2 = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result_2 as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method_2, result_2, 0x8035_3930);
    if (0u32.wrapping_sub(result_3) | result_3) >> 31 != 0 {
        let field_ae4 = read_u32(this + 0xAE4);
        if field_ae4 != 0 {
            call1(platform::rel(0x80A4_29C0usize), this as u32);
        }
    }
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394_2 + 0x10) as usize;
    call1(method_3, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(platform::rel(0x80A4_26F0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A425F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a425f0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A42600` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a42600(this: usize) -> u32 {
    let field_ac4 = read_u32(this + 0xAC4);
    if field_ac4 != 0 {
        let result = call2(0x8007_8520, field_ac4, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A42660` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_virtual_80a42660(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 == 1 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_3, result, 0x8035_3930);
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0xD4) as usize;
            let result_3 = call2(method_2, this as u32, platform::rel(0x80B7_0B28u32));
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A42BA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a42ba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A42BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a42bb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A42CB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a42cb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A42DB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a42db0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A42DC0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a42dc0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A42DD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a42dd0() -> u32 {
    1
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A42DE0` (`d_enemiesNP`), 420 bytes.
pub unsafe fn step_through_80161800_80a42de0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xAC4) as u32) != 0 {
            let field_ac4 = read_u32(this + 0xAC4);
            if field_ac4 != 0 {
                let chosen: u32;
                if field_ac4.wrapping_add(0x64) != 0 {
                    chosen = field_ac4;
                } else {
                    chosen = field_ac4.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_ac4.wrapping_add(0x64), (this + 0xAC4) as u32, chosen);
            }
        }
        if (this as u32) != 0 {
            if ((this + 0xA4C) as u32) != 0 {
                let field_a4c = read_u32(this + 0xA4C);
                if field_a4c != 0 {
                    let chosen_2: u32;
                    if field_a4c.wrapping_add(0x64) != 0 {
                        chosen_2 = field_a4c;
                    } else {
                        chosen_2 = field_a4c.wrapping_add(0x64);
                    }
                    call3(0x8016_1800, field_a4c.wrapping_add(0x64), (this + 0xA4C) as u32, chosen_2);
                }
            }
            call2(0x8016_76A0, (this + 0xA20) as u32, 0xFFFF_FFFF);
            if ((this + 0x9E8) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9E8) as u32, 0);
            }
            if ((this + 0x9B0) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9B0) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x970) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x930) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
                if ((this + 0x864) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x864) as u32, 0);
                }
                if ((this + 0x82C) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x82C) as u32, 0);
                }
                call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
                call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                    if (this as u32) != 0 {
                        call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                        call2(0x8009_5130, this as u32, 0);
                    }
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A42F90` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a42f90() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B3_FF60usize));
    let global_2 = read_u32(platform::rel(0x80B3_FF64usize));
    let global_3 = read_u32(platform::rel(0x80B3_FF68usize));
    let global_4 = read_u32(platform::rel(0x80B3_FF6Cusize));
    let global_5 = read_u32(platform::rel(0x80B3_FF70usize));
    let global_6 = read_u32(platform::rel(0x80B3_FF74usize));
    let global_7 = read_u32(platform::rel(0x80B3_FF78usize));
    let global_8 = read_u32(platform::rel(0x80B3_FF7Cusize));
    let global_9 = read_u32(platform::rel(0x80B3_FF80usize));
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
    method_call(platform::rel(0x80B7_0AE8u32), platform::rel(0x80B3_FFA8u32), platform::rel(0x80B3_FF78u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0AE8usize), platform::rel(0x80B3_FFF0u32));
    write_u32(platform::rel(0x80B7_0AF4usize), local_44);
    write_u32(platform::rel(0x80B7_0AF8usize), local_48);
    write_u32(platform::rel(0x80B7_0AFCusize), local_4c);
    write_u32(platform::rel(0x80B7_0B00usize), local_38);
    write_u32(platform::rel(0x80B7_0B04usize), local_3c);
    write_u32(platform::rel(0x80B7_0B08usize), local_40);
    write_u32(platform::rel(0x80B7_0B0Cusize), local_2c);
    write_u32(platform::rel(0x80B7_0B10usize), local_30);
    write_u32(platform::rel(0x80B7_0B14usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0AE8u32), platform::rel(0x80A4_3150u32), platform::rel(0x80B7_0AD8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B3_FF84usize));
    let global_11 = read_u32(platform::rel(0x80B3_FF88usize));
    let global_12 = read_u32(platform::rel(0x80B3_FF8Cusize));
    let global_13 = read_u32(platform::rel(0x80B3_FF90usize));
    let global_14 = read_u32(platform::rel(0x80B3_FF94usize));
    let global_15 = read_u32(platform::rel(0x80B3_FF98usize));
    let global_16 = read_u32(platform::rel(0x80B3_FF9Cusize));
    let global_17 = read_u32(platform::rel(0x80B3_FFA0usize));
    let global_18 = read_u32(platform::rel(0x80B3_FFA4usize));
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
    method_call(platform::rel(0x80B7_0B28u32), platform::rel(0x80B3_FFCCu32), platform::rel(0x80B3_FF9Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0B28usize), platform::rel(0x80B3_FFF0u32));
    write_u32(platform::rel(0x80B7_0B34usize), local_20);
    write_u32(platform::rel(0x80B7_0B38usize), local_24);
    write_u32(platform::rel(0x80B7_0B3Cusize), local_28);
    write_u32(platform::rel(0x80B7_0B40usize), local_14);
    write_u32(platform::rel(0x80B7_0B44usize), local_18);
    write_u32(platform::rel(0x80B7_0B48usize), local_1c);
    write_u32(platform::rel(0x80B7_0B4Cusize), global_10);
    write_u32(platform::rel(0x80B7_0B50usize), local_c);
    write_u32(platform::rel(0x80B7_0B54usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_0B28u32), platform::rel(0x80A4_3150u32), platform::rel(0x80B7_0B18u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A431B0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a431b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A43240` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a43240(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A433F0` (`d_enemiesNP`), 464 bytes.
pub unsafe fn step_through_800272f0_80a433f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_C710usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_C710usize) + 4)));
    let global_2 = read_f32(platform::rel(0x80B2_C6FCusize));
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 4, (field_4 >> 16) & 0xF);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(this + 0x900, 0);
    let global_3 = read_f32(platform::rel(0x80B2_C700usize));
    write_u8(this + 0x912, field_4 as u8);
    write_u16(this + 0x910, (field_4 & 0xFF00) as u16);
    write_f32(this + 0x8FC, (f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32);
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let method_call = platform::guest_fn!(0x8002_72F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_4 & 0xFF00, 0, field_4, (f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32, fsubs(local_8, global));
    call2(0x8002_7310, this as u32, 3);
    let global_4 = read_f32(platform::rel(0x80B2_C704usize));
    let global_5 = read_f32(platform::rel(0x80B2_C708usize));
    let global_6 = read_f32(platform::rel(0x80B2_C70Cusize));
    write_f32(this + 0x318, global_4);
    let field_8f4 = read_u32(this + 0x8F4);
    write_f32(this + 0x31C, global_4);
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_6);
    let global_7 = read_u32(0x8042_9DD0);
    if global_7 != field_8f4 {
        if field_8f4 != 0 {
            let chosen: u32;
            if field_8f4.wrapping_add(0x64) != 0 {
                chosen = field_8f4;
            } else {
                chosen = field_8f4.wrapping_add(0x64);
            }
            let method_call = platform::guest_fn!(0x8016_1800, fn(u32, u32, u32, f32, f32) -> u32);
            method_call(field_8f4.wrapping_add(0x64), (this + 0x8F4) as u32, chosen, global_5, global_4);
        }
        if global_7 != 0 {
            let chosen_2: u32;
            if global_7.wrapping_add(0x64) != 0 {
                chosen_2 = global_7;
            } else {
                chosen_2 = global_7.wrapping_add(0x64);
            }
            call3(0x8016_1750, global_7.wrapping_add(0x64), (this + 0x8F4) as u32, chosen_2);
        }
    }
    let field_8f4_2 = read_u32(this + 0x8F4);
    let result_5 = call2(0x8007_8520, field_8f4_2, 0);
    call2(0x8001_4820, result_5, (this + 0x8D0) as u32);
    let global_8 = read_f32(platform::rel(0x80B2_C70Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_u16(this + 0x8D8, 0x1E);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x8D0) as u32, fsubs(f64::from(field_ac), f64::from(global_8)), -(fadds(f64::from(global_8), f64::from(field_b0))), field_b4);
    let result_8 = call1(platform::rel(0x80A4_3660usize), this as u32);
    if result_8 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_0B68u32));
    } else {
        let result_10 = call2(platform::rel(0x80A4_36C0usize), this as u32, result_8);
        if result_10 == 0 {
            return 2;
        }
        call1(platform::rel(0x80A4_3810usize), this as u32);
        call1(platform::rel(0x80A4_3910usize), this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B7_0BA8u32));
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A435F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a435f0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A43600` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a43600(this: usize) -> u32 {
    let field_8f4 = read_u32(this + 0x8F4);
    if field_8f4 != 0 {
        let result = call2(0x8007_8520, field_8f4, 0);
        call2(0x8001_4860, result, (this + 0x8D0) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A43980` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a43980() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A43990` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a43990() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A43A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a43a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A43A30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a43a30() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A43AE0` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80161800_80a43ae0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x8F4) as u32) != 0 {
            let field_8f4 = read_u32(this + 0x8F4);
            if field_8f4 != 0 {
                let chosen: u32;
                if field_8f4.wrapping_add(0x64) != 0 {
                    chosen = field_8f4;
                } else {
                    chosen = field_8f4.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_8f4.wrapping_add(0x64), (this + 0x8F4) as u32, chosen);
            }
        }
        call2(0x8001_45F0, (this + 0x8D0) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
            if ((this + 0x864) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x864) as u32, 0);
            }
            if ((this + 0x82C) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x82C) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                    call2(0x8009_5130, this as u32, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A43E20` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a43e20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A43EB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a43eb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44080` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_800277a0_80a44080(this: usize) -> u32 {
    call2(0x8002_77A0, this as u32, 0);
    let global = read_f32(platform::rel(0x80B2_C720usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call1(0x8002_72F0, this as u32);
    call2(0x8002_7380, this as u32, 3);
    call1(0x8002_73F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_0BE8u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44110` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a44110(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44160` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_80a441e0_80a44160(arg3: u32) -> u32 {
    call1(platform::rel(0x80A4_41E0usize), arg3);
    let global = read_f32(0x8042_B350);
    let method_call = platform::guest_fn!(0x8002_7E00, fn(u32, u32, f32) -> u32);
    method_call(arg3, 0, global);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A441B0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80a441b0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x534));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A44260` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a44260() {
}

/// Stores to `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80A44270` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_b4_80a44270(this: usize) {
    let global = read_f32(platform::rel(0x80B2_C724usize));
    write_f32(this + 0xB4, global);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A44280` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80a44280(this: usize) -> u32 {
    let field_9fc = u32::from(read_u8(this + 0x9FC));
    if field_9fc != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_0C28u32));
    result
}

/// Calls `0x80027470`.
///
/// # Original (untabled)
/// - Address: `0x80A442B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80027470_80a442b0(arg3: u32) -> u32 {
    let result = call2(0x8002_7470, arg3, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A442C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a442c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A443C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a443c0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A443D0` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_8016d4b0_80a443d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x8D0) as u32) != 0 {
            write_u32(this + 0x8D0, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x8D0) as u32, 0x8032_9958);
            if ((this + 0x8D0) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x8D0) as u32, 0);
            }
        }
        if (this as u32) != 0 {
            call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
            if ((this + 0x864) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x864) as u32, 0);
            }
            if ((this + 0x82C) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x82C) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                    call2(0x8009_5130, this as u32, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44710` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a44710(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A447A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a447a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44940` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_800277a0_80a44940(this: usize) -> u32 {
    let global = read_f32(0x8042_B354);
    let field_b0 = read_f32(this + 0xB0);
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x8DC, field_4 & 0xF);
    write_u32(this + 0x8E0, (field_4 >> 4) & 0xF);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(0x8002_77A0, fn(u32, u32, f32) -> u32);
    method_call(this as u32, 0, field_b0);
    let global_2 = read_f32(platform::rel(0x80B2_C730usize));
    let global_3 = read_f32(platform::rel(0x80B2_C734usize));
    let global_4 = read_f32(platform::rel(0x80B2_C738usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_3);
    let method_call = platform::guest_fn!(0x8002_72F0, fn(u32, f32, f32) -> u32);
    method_call(this as u32, global_3, global_2);
    call2(0x8002_7420, this as u32, 3);
    call2(0x8002_7380, this as u32, 3);
    call1(0x8002_73F0, this as u32);
    let pointer = read_u32(0x8042_9D40) as usize;
    let field_38 = read_u32(pointer + 0x38);
    if field_38 != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_C73Cusize));
        let global_6 = read_f32(platform::rel(0x80B2_C740usize));
        write_f32(this + 0x318, global_5);
        write_f32(this + 0x31C, global_6);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_0C68u32));
    1
}

/// Calls `0x80027E00`.
///
/// # Original (untabled)
/// - Address: `0x80A44AA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_80027e00_80a44aa0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_C738usize));
    let method_call = platform::guest_fn!(0x8002_7E00, fn(u32, u32, f32) -> u32);
    method_call(arg3, 0, global);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44B00` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80065cc0_80a44b00(this: usize, arg4: u32, _arg5: u32, arg6: u32, value1: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_C734usize));
    let field_8d4 = read_f32(this + 0x8D4);
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: f32;
    if !(field_8d4 == global) {
        let field_ec = read_f32(this + 0xEC);
        let chosen_4: u32;
        if field_ec < global {
            chosen_4 = 1;
        } else {
            chosen_4 = 0;
        }
        let field_8d4_2 = read_f32(this + 0x8D4);
        let global_2 = read_f32(platform::rel(0x80B2_C734usize));
        let chosen_5: u32;
        if field_8d4_2 < global_2 {
            chosen_5 = 1;
        } else {
            chosen_5 = 0;
        }
        if chosen_4 == chosen_5 {
            let chosen_6: u32;
            if 0 != 0 {
                let method_call = platform::guest_fn!(0x8006_5CC0, fn(u32, u32, u32, u32, f32, f32) -> u32);
                let result = method_call(this as u32, arg4, platform::rel(0x80B3_0000u32), chosen_4, value1, field_8d4_2);
                chosen_6 = result;
            } else {
                chosen_6 = chosen_5;
            }
            let field_ec_2 = read_f32(this + 0xEC);
            write_f32(this + 0x8D4, field_ec_2);
            return chosen_6;
        }
        chosen = chosen_5;
        chosen_2 = chosen_4;
        chosen_3 = field_8d4_2;
    } else {
        chosen = this as u32;
        chosen_2 = arg6;
        chosen_3 = global;
    }
    let chosen_7: u32;
    if 1 != 0 {
        let method_call = platform::guest_fn!(0x8006_5CC0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        let result_2 = method_call(this as u32, arg4, platform::rel(0x80B3_0000u32), chosen_2, value1, chosen_3);
        chosen_7 = result_2;
    } else {
        chosen_7 = chosen;
    }
    let field_ec_3 = read_f32(this + 0xEC);
    write_f32(this + 0x8D4, field_ec_3);
    chosen_7
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A44C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a44c90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A44D60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a44d60() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A44D70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a44d70() -> u32 {
    0
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44D80` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_801676a0_80a44d80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_76A0, arg3.wrapping_add(0x89C), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x864) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x864), 0);
            }
            if arg3.wrapping_add(0x82C) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x82C), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x7EC), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x7AC), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x76C), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x74C), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8001_45F0, arg3.wrapping_add(0x698), 0xFFFF_FFFF);
                if arg3 != 0 {
                    call2(0x8007_F810, arg3.wrapping_add(0x534), 0xFFFF_FFFF);
                    call2(0x8009_5130, arg3, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44E70` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a44e70() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_13C0usize));
    let global_2 = read_u32(platform::rel(0x80B4_13CCusize));
    let global_3 = read_u32(platform::rel(0x80B4_13C4usize));
    let global_4 = read_u32(platform::rel(0x80B4_13C8usize));
    let global_5 = read_u32(platform::rel(0x80B4_13D0usize));
    let global_6 = read_u32(platform::rel(0x80B4_13D4usize));
    let global_7 = read_u32(platform::rel(0x80B4_13D8usize));
    let global_8 = read_u32(platform::rel(0x80B4_13DCusize));
    let global_9 = read_u32(platform::rel(0x80B4_13E0usize));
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
    method_call(platform::rel(0x80B7_0C68u32), platform::rel(0x80B4_13E4u32), platform::rel(0x80B4_13D8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0C68usize), platform::rel(0x80B4_1404u32));
    write_u32(platform::rel(0x80B7_0C74usize), local_20);
    write_u32(platform::rel(0x80B7_0C78usize), local_24);
    write_u32(platform::rel(0x80B7_0C7Cusize), local_28);
    write_u32(platform::rel(0x80B7_0C80usize), local_14);
    write_u32(platform::rel(0x80B7_0C84usize), local_18);
    write_u32(platform::rel(0x80B7_0C88usize), local_1c);
    write_u32(platform::rel(0x80B7_0C8Cusize), local_8);
    write_u32(platform::rel(0x80B7_0C90usize), local_c);
    write_u32(platform::rel(0x80B7_0C94usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_0C68u32), platform::rel(0x80A4_4F80u32), platform::rel(0x80B7_0C58u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A44FE0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a44fe0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A45070` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a45070(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A45560` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_80a456c0_80a45560(this: usize) -> u32 {
    let field_acc = read_u32(this + 0xACC);
    if field_acc != 0 {
        call1(platform::rel(0x80A4_56C0usize), this as u32);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x80B2_C780usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x698) as u32, fsubs(f64::from(field_ac), f64::from(global)), -(fadds(f64::from(global), f64::from(field_b0))), field_b4);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A455E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a455e0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A455F0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a455f0(this: usize) -> u32 {
    let field_ac4 = read_u32(this + 0xAC4);
    if field_ac4 != 0 {
        let result = call2(0x8007_8520, field_ac4, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A45760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a45760() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A45770` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a45770() {
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A457F0` (`d_enemiesNP`), 420 bytes.
pub unsafe fn step_through_80161800_80a457f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xAC4) as u32) != 0 {
            let field_ac4 = read_u32(this + 0xAC4);
            if field_ac4 != 0 {
                let chosen: u32;
                if field_ac4.wrapping_add(0x64) != 0 {
                    chosen = field_ac4;
                } else {
                    chosen = field_ac4.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_ac4.wrapping_add(0x64), (this + 0xAC4) as u32, chosen);
            }
        }
        if (this as u32) != 0 {
            if ((this + 0xA4C) as u32) != 0 {
                let field_a4c = read_u32(this + 0xA4C);
                if field_a4c != 0 {
                    let chosen_2: u32;
                    if field_a4c.wrapping_add(0x64) != 0 {
                        chosen_2 = field_a4c;
                    } else {
                        chosen_2 = field_a4c.wrapping_add(0x64);
                    }
                    call3(0x8016_1800, field_a4c.wrapping_add(0x64), (this + 0xA4C) as u32, chosen_2);
                }
            }
            call2(0x8016_76A0, (this + 0xA20) as u32, 0xFFFF_FFFF);
            if ((this + 0x9E8) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9E8) as u32, 0);
            }
            if ((this + 0x9B0) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9B0) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x970) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x930) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
                if ((this + 0x864) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x864) as u32, 0);
                }
                if ((this + 0x82C) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x82C) as u32, 0);
                }
                call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
                call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                    if (this as u32) != 0 {
                        call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                        call2(0x8009_5130, this as u32, 0);
                    }
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A459A0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a459a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_1A38usize));
    let global_2 = read_u32(platform::rel(0x80B4_1A44usize));
    let global_3 = read_u32(platform::rel(0x80B4_1A3Cusize));
    let global_4 = read_u32(platform::rel(0x80B4_1A40usize));
    let global_5 = read_u32(platform::rel(0x80B4_1A48usize));
    let global_6 = read_u32(platform::rel(0x80B4_1A4Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_1A50usize));
    let global_8 = read_u32(platform::rel(0x80B4_1A54usize));
    let global_9 = read_u32(platform::rel(0x80B4_1A58usize));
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
    method_call(platform::rel(0x80B7_0CA8u32), platform::rel(0x80B4_1A5Cu32), platform::rel(0x80B4_1A50u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0CA8usize), platform::rel(0x80B4_1A80u32));
    write_u32(platform::rel(0x80B7_0CB4usize), local_20);
    write_u32(platform::rel(0x80B7_0CB8usize), local_24);
    write_u32(platform::rel(0x80B7_0CBCusize), local_28);
    write_u32(platform::rel(0x80B7_0CC0usize), local_14);
    write_u32(platform::rel(0x80B7_0CC4usize), local_18);
    write_u32(platform::rel(0x80B7_0CC8usize), local_1c);
    write_u32(platform::rel(0x80B7_0CCCusize), local_8);
    write_u32(platform::rel(0x80B7_0CD0usize), local_c);
    write_u32(platform::rel(0x80B7_0CD4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_0CA8u32), platform::rel(0x80A4_5AB0u32), platform::rel(0x80B7_0C98u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A45B10` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a45b10(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A45BA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a45ba0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A45FB0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8007f950_80a45fb0(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x534) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A4_6200usize), this as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(platform::rel(0x80A4_6090usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A46020` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a46020() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A46030` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80078520_80a46030(this: usize) -> u32 {
    let field_ac4 = read_u32(this + 0xAC4);
    if field_ac4 != 0 {
        let result = call2(0x8007_8520, field_ac4, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A463F0` (`d_enemiesNP`), 420 bytes.
pub unsafe fn step_through_80161800_80a463f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xAC4) as u32) != 0 {
            let field_ac4 = read_u32(this + 0xAC4);
            if field_ac4 != 0 {
                let chosen: u32;
                if field_ac4.wrapping_add(0x64) != 0 {
                    chosen = field_ac4;
                } else {
                    chosen = field_ac4.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_ac4.wrapping_add(0x64), (this + 0xAC4) as u32, chosen);
            }
        }
        if (this as u32) != 0 {
            if ((this + 0xA4C) as u32) != 0 {
                let field_a4c = read_u32(this + 0xA4C);
                if field_a4c != 0 {
                    let chosen_2: u32;
                    if field_a4c.wrapping_add(0x64) != 0 {
                        chosen_2 = field_a4c;
                    } else {
                        chosen_2 = field_a4c.wrapping_add(0x64);
                    }
                    call3(0x8016_1800, field_a4c.wrapping_add(0x64), (this + 0xA4C) as u32, chosen_2);
                }
            }
            call2(0x8016_76A0, (this + 0xA20) as u32, 0xFFFF_FFFF);
            if ((this + 0x9E8) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9E8) as u32, 0);
            }
            if ((this + 0x9B0) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9B0) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x970) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x930) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
                if ((this + 0x864) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x864) as u32, 0);
                }
                if ((this + 0x82C) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x82C) as u32, 0);
                }
                call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
                call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                    if (this as u32) != 0 {
                        call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                        call2(0x8009_5130, this as u32, 0);
                    }
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A465A0` (`d_enemiesNP`), 332 bytes.
pub unsafe fn step_through_8015f7c0_80a465a0() -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_20B8usize));
    let global_2 = read_u32(platform::rel(0x80B4_20C4usize));
    let global_3 = read_u32(platform::rel(0x80B4_20BCusize));
    let global_4 = read_u32(platform::rel(0x80B4_20C0usize));
    let global_5 = read_u32(platform::rel(0x80B4_20C8usize));
    let global_6 = read_u32(platform::rel(0x80B4_20CCusize));
    let global_7 = read_u32(platform::rel(0x80B4_20D0usize));
    let global_8 = read_u32(platform::rel(0x80B4_20D4usize));
    let global_9 = read_u32(platform::rel(0x80B4_20D8usize));
    write_u32(stack + 0x10, global);
    write_u32(stack + 0x14, global_3);
    write_u32(stack + 0x18, global_4);
    write_u32(stack + 0x1C, global_2);
    write_u32(stack + 0x20, global_5);
    write_u32(stack + 0x24, global_6);
    write_u32(stack + 0x28, global_7);
    write_u32(stack + 0x2C, global_8);
    write_u32(stack + 0x30, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0CE8u32), platform::rel(0x80B4_20DCu32), platform::rel(0x80B4_20D0u32), global_8, global_7, global_6, global_5, global_2);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u32(platform::rel(0x80B7_0CE8usize), platform::rel(0x80B4_20FCu32));
    write_u32(platform::rel(0x80B7_0CF4usize), local_30);
    write_u32(platform::rel(0x80B7_0CF8usize), local_34);
    write_u32(platform::rel(0x80B7_0CFCusize), local_38);
    write_u32(platform::rel(0x80B7_0D00usize), local_24);
    write_u32(platform::rel(0x80B7_0D04usize), local_28);
    write_u32(platform::rel(0x80B7_0D08usize), local_2c);
    write_u32(platform::rel(0x80B7_0D0Cusize), local_18);
    write_u32(platform::rel(0x80B7_0D10usize), local_1c);
    write_u32(platform::rel(0x80B7_0D14usize), local_20);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0CE8u32), platform::rel(0x80A4_66F0u32), platform::rel(0x80B7_0CD8u32), local_1c, local_18, local_2c, local_28, local_24);
    let global_10 = read_f32(platform::rel(0x80B2_C7C4usize));
    let global_11 = read_f32(platform::rel(0x80B2_C7B0usize));
    let global_12 = read_f32(platform::rel(0x80B2_C7C8usize));
    write_f32(platform::rel(0x80B7_0D18usize), global_10);
    write_f32(platform::rel(0x80B7_0D1Cusize), global_11);
    write_f32(platform::rel(0x80B7_0D20usize), global_11);
    write_f32(platform::rel(0x80B7_0D24usize), global_12);
    write_f32(stack + 8, global_10);
    write_f32(stack + 0xC, global_11);
    write_f32(stack, global_11);
    write_f32(stack + 4, global_12);
    platform::rel(0x80B7_0D18u32)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A46750` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a46750(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A467E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a467e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A469F0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_800277a0_80a469f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if field_4 & 0xF == 0 {
        let global = read_f32(platform::rel(0x80B2_C7D8usize));
        write_f32(this + 0xAE0, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_C7DCusize));
        write_f32(this + 0xAE0, global_2);
    }
    call2(0x8002_77A0, this as u32, 0);
    let global_3 = read_f32(platform::rel(0x80B2_C7E0usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    call1(0x8002_72F0, this as u32);
    call2(0x8002_7380, this as u32, 3);
    call1(0x8002_73F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_0D48u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A46AB0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a46ab0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80027E00`.
///
/// # Original (untabled)
/// - Address: `0x80A46B00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_80027e00_80a46b00(arg3: u32) -> u32 {
    let global = read_f32(0x8042_B350);
    let method_call = platform::guest_fn!(0x8002_7E00, fn(u32, u32, f32) -> u32);
    method_call(arg3, 0, global);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A46B60` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_virtual_80a46b60(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 == 1 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_3, result, platform::rel(0x80B7_0D48u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0xD4) as usize;
            let result_3 = call2(method_2, this as u32, platform::rel(0x80B7_0D88u32));
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A46CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a46ca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A46CB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a46cb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A46DE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a46de0() {
}

/// Calls `0x80064610`.
///
/// # Original (untabled)
/// - Address: `0x80A46F60` (`d_enemiesNP`), 20 bytes.
pub unsafe fn forward_to_80064610_80a46f60(arg3: u32, arg4: u32) -> u32 {
    let result = call5(0x8006_4610, 0x196, arg4, arg3, 0, 0);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A46F80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a46f80() -> u32 {
    1
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A46F90` (`d_enemiesNP`), 372 bytes.
pub unsafe fn step_through_80161800_80a46f90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0xA4C) as u32) != 0 {
                let field_a4c = read_u32(this + 0xA4C);
                if field_a4c != 0 {
                    let chosen: u32;
                    if field_a4c.wrapping_add(0x64) != 0 {
                        chosen = field_a4c;
                    } else {
                        chosen = field_a4c.wrapping_add(0x64);
                    }
                    call3(0x8016_1800, field_a4c.wrapping_add(0x64), (this + 0xA4C) as u32, chosen);
                }
            }
            call2(0x8016_76A0, (this + 0xA20) as u32, 0xFFFF_FFFF);
            if ((this + 0x9E8) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9E8) as u32, 0);
            }
            if ((this + 0x9B0) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x9B0) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x970) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x930) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x8F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x8D0) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8016_76A0, (this + 0x89C) as u32, 0xFFFF_FFFF);
                if ((this + 0x864) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x864) as u32, 0);
                }
                if ((this + 0x82C) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x82C) as u32, 0);
                }
                call2(0x8016_9D20, (this + 0x7EC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x7AC) as u32, 0xFFFF_FFFF);
                call2(0x8016_9D20, (this + 0x76C) as u32, 0xFFFF_FFFF);
                call2(0x8006_9060, (this + 0x74C) as u32, 0xFFFF_FFFF);
                if (this as u32) != 0 {
                    call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
                    if (this as u32) != 0 {
                        call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                        call2(0x8009_5130, this as u32, 0);
                    }
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A47110` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a47110() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_2730usize));
    let global_2 = read_u32(platform::rel(0x80B4_2734usize));
    let global_3 = read_u32(platform::rel(0x80B4_2738usize));
    let global_4 = read_u32(platform::rel(0x80B4_273Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_2740usize));
    let global_6 = read_u32(platform::rel(0x80B4_2744usize));
    let global_7 = read_u32(platform::rel(0x80B4_2748usize));
    let global_8 = read_u32(platform::rel(0x80B4_274Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_2750usize));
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
    method_call(platform::rel(0x80B7_0D48u32), platform::rel(0x80B4_2778u32), platform::rel(0x80B4_2748u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_0D48usize), platform::rel(0x80B4_27C0u32));
    write_u32(platform::rel(0x80B7_0D54usize), local_44);
    write_u32(platform::rel(0x80B7_0D58usize), local_48);
    write_u32(platform::rel(0x80B7_0D5Cusize), local_4c);
    write_u32(platform::rel(0x80B7_0D60usize), local_38);
    write_u32(platform::rel(0x80B7_0D64usize), local_3c);
    write_u32(platform::rel(0x80B7_0D68usize), local_40);
    write_u32(platform::rel(0x80B7_0D6Cusize), local_2c);
    write_u32(platform::rel(0x80B7_0D70usize), local_30);
    write_u32(platform::rel(0x80B7_0D74usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_0D48u32), platform::rel(0x80A4_72D0u32), platform::rel(0x80B7_0D38u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B4_2754usize));
    let global_11 = read_u32(platform::rel(0x80B4_2758usize));
    let global_12 = read_u32(platform::rel(0x80B4_275Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_2760usize));
    let global_14 = read_u32(platform::rel(0x80B4_2764usize));
    let global_15 = read_u32(platform::rel(0x80B4_2768usize));
    let global_16 = read_u32(platform::rel(0x80B4_276Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_2770usize));
    let global_18 = read_u32(platform::rel(0x80B4_2774usize));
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
    method_call(platform::rel(0x80B7_0D88u32), platform::rel(0x80B4_27A0u32), platform::rel(0x80B4_276Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_0D88usize), platform::rel(0x80B4_27C0u32));
    write_u32(platform::rel(0x80B7_0D94usize), local_20);
    write_u32(platform::rel(0x80B7_0D98usize), local_24);
    write_u32(platform::rel(0x80B7_0D9Cusize), local_28);
    write_u32(platform::rel(0x80B7_0DA0usize), local_14);
    write_u32(platform::rel(0x80B7_0DA4usize), local_18);
    write_u32(platform::rel(0x80B7_0DA8usize), local_1c);
    write_u32(platform::rel(0x80B7_0DACusize), global_10);
    write_u32(platform::rel(0x80B7_0DB0usize), local_c);
    write_u32(platform::rel(0x80B7_0DB4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_0D88u32), platform::rel(0x80A4_72D0u32), platform::rel(0x80B7_0D78u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A47330` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a47330(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A473C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a473c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A47510` (`d_enemiesNP`), 476 bytes.
pub unsafe fn step_through_80a48390_80a47510(this: usize) -> u32 {
    call1(platform::rel(0x80A4_8390usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_C8A4usize));
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x678, field_ac);
    write_u32(this + 0x628, 1);
    write_u32(this + 0x62C, 0xFFFF_8000);
    write_u32(this + 0x630, 0x8000);
    write_u32(this + 0x634, 0);
    write_u32(this + 0x638, 0);
    write_u32(this + 0x63C, 0);
    write_u32(this + 0x640, 0x0002_0000);
    write_u32(this + 0x644, 1);
    write_u32(this + 0x648, 0x2000);
    write_u32(this + 0x64C, 0x0001_C000);
    write_u32(this + 0x650, 0xC000);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x628) as u32, (this + 0x638) as u32, (this + 0x644) as u32, 0x0001_C000, 0x2000, 0x0002_0000, global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_C880u32));
    let global_2 = read_f32(platform::rel(0x80B2_C824usize));
    let field_dc = read_f32(this + 0xDC);
    let global_3 = read_f32(platform::rel(0x80B2_C8ACusize));
    let global_4 = read_f32(platform::rel(0x80B2_C8A8usize));
    let field_e0 = read_f32(this + 0xE0);
    write_f32(this + 0x618, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x620, (f64::from(global_3) * f64::from(field_dc)) as f32);
    write_f32(this + 0x61C, (f64::from(global_4) * f64::from(field_e0)) as f32);
    write_f32(this + 0x624, (f64::from(global_4) * f64::from(field_e0)) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, (f64::from(global_4) * f64::from(field_e0)) as f32, global_4, (f64::from(global_2) * f64::from(field_dc)) as f32, field_dc);
    let field_618 = read_f32(this + 0x618);
    let field_61c = read_f32(this + 0x61C);
    let field_620 = read_f32(this + 0x620);
    let field_624 = read_f32(this + 0x624);
    let global_5 = read_f32(platform::rel(0x80B2_C8B0usize));
    let global_6 = read_f32(platform::rel(0x80B2_C874usize));
    let global_7 = read_f32(platform::rel(0x80B2_C870usize));
    let global_8 = read_f32(platform::rel(0x80B2_C87Cusize));
    let global_9 = read_f32(platform::rel(0x80B2_C878usize));
    let global_10 = read_f32(platform::rel(0x80B2_C8B4usize));
    let global_11 = read_f32(platform::rel(0x80B2_C8B8usize));
    let global_12 = read_f32(platform::rel(0x80B2_C8BCusize));
    let global_13 = read_f32(platform::rel(0x80B2_C8C0usize));
    let global_14 = read_f32(platform::rel(0x80B2_C8C4usize));
    write_f32(this + 0x164, field_618);
    write_f32(this + 0x168, field_61c);
    write_f32(this + 0x16C, field_620);
    write_f32(this + 0x170, field_624);
    write_f32(this + 0x114, global_5);
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_9);
    write_f32(this + 0x31C, global_8);
    write_f32(this + 0x328, global_10);
    write_f32(this + 0x32C, global_11);
    write_f32(this + 0xF4, global_12);
    write_f32(this + 0xF8, global_13);
    write_f32(this + 0xFC, global_14);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, platform::rel(0x80B2_C870u32), global_13, global_12, global_11, global_10, global_5, field_624, field_620, field_61c);
    write_u8(this + 0x348, result_5 as u8);
    let field_7fbd3e5c = read_u16(((result_5.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u32(this + 0x654, 0);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    call2(platform::rel(0x80A4_8520usize), this as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_0DC8u32));
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A476F0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80a47d90_80a476f0(this: usize) -> u32 {
    let field_66c = read_u32(this + 0x66C);
    if field_66c != 0 {
        write_u32(this + 0x66C, field_66c.wrapping_sub(1));
    }
    let field_6a0 = u32::from(read_u8(this + 0x6A0));
    if field_6a0 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x28) as usize;
        let result = call2(method_3, (this + 0x394) as u32, field_66c);
        let vtable = read_u32(result as usize) as usize;
        let method = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method, result, 0x8035_8004);
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
            call1(platform::rel(0x80A4_7D90usize), this as u32);
        }
    }
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A477A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a477a0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A477D0` (`d_enemiesNP`), 364 bytes.
pub unsafe fn return_1_80a477d0() -> u32 {
    1
}

/// Calls `0x80A477F0`.
///
/// # Original (untabled)
/// - Address: `0x80A477E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a477f0_80a477e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A4_77F0usize), arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A477F0` (`d_enemiesNP`), 332 bytes.
pub unsafe fn step_through_80064af0_80a477f0(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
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
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x5E8) as u32, local_28, local_2c, local_30);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x5E8) as u32, (stack + 8) as u32);
    let field_67c = read_f32(this + 0x67C);
    let global = read_f32(platform::rel(0x80B2_C8C4usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x60) as u32, global, field_67c, global);
    call3(0x801C_0540, (this + 0x5E8) as u32, (stack + 0x60) as u32, (this + 0x5E8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x5E8) as u32, (stack + 4) as u32);
    let field_67c_2 = read_f32(this + 0x67C);
    let global_2 = read_f32(platform::rel(0x80B2_C8C4usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, global_2, -field_67c_2, global_2);
    call3(0x801C_0540, (this + 0x5E8) as u32, (stack + 0x30) as u32, (this + 0x5E8) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x5E8) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x5E8) as u32);
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x14, field_464);
    write_f32(stack + 0x18, field_468);
    write_f32(stack + 0x1C, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, (stack + 0x14) as u32, field_468, field_46c);
    let result_12 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_12
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A47940` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_800964a0_80a47940(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result == 2 {
            return result;
        }
        write_u8(this + 0x6A0, 1);
        write_u32(this + 0x654, object_4 as u32);
        chosen = result;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F4) as usize;
        let result_2 = call3(method_3, object_4 as u32, this as u32, 0);
        let chosen_2: u32;
        if result_2 != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method, (this + 0x394) as u32);
            let vtable = read_u32(result_3 as usize) as usize;
            let method_4 = read_u32(vtable + 0x14) as usize;
            let result_4 = call2(method_4, result_3, platform::rel(0x80B7_0E08u32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                call2(method_2, this as u32, platform::rel(0x80B7_0DC8u32));
            }
            let field_ac = read_f32(this + 0xAC);
            let global = read_f32(platform::rel(0x80B2_C8C4usize));
            write_f32(this + 0xE8, global);
            let field_d0 = read_f32(this + 0xD0);
            let object_4_2 = read_u32(arg5 + 4) as usize;
            let field_ac_2 = read_f32(object_4_2 + 0xAC);
            let field_d0_2 = read_f32(object_4_2 + 0xD0);
            let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32) -> u32);
            let result_6 = method_call(object_4_2 as u32, fadds(f64::from(field_ac_2), f64::from(field_d0_2)), fadds(f64::from(field_ac), f64::from(field_d0)));
            write_u8(this + 0x348, result_6 as u8);
            let field_7fbd3e5c = read_u16(((result_6.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            chosen_2 = result_6;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A47A70` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_800964a0_80a47a70(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        write_u8(this + 0x6A0, 1);
        write_u32(this + 0x654, object_4 as u32);
        chosen = result;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F4) as usize;
        let result_2 = call3(method_3, object_4 as u32, this as u32, 0);
        let chosen_2: u32;
        if result_2 != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_3 = call1(method, (this + 0x394) as u32);
            let vtable = read_u32(result_3 as usize) as usize;
            let method_4 = read_u32(vtable + 0x14) as usize;
            let result_4 = call2(method_4, result_3, platform::rel(0x80B7_0E08u32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                call2(method_2, this as u32, platform::rel(0x80B7_0DC8u32));
            }
            let field_ac = read_f32(this + 0xAC);
            let global = read_f32(platform::rel(0x80B2_C8C4usize));
            write_f32(this + 0xE8, global);
            let field_d0 = read_f32(this + 0xD0);
            let object_4_2 = read_u32(arg5 + 4) as usize;
            let field_ac_2 = read_f32(object_4_2 + 0xAC);
            let field_d0_2 = read_f32(object_4_2 + 0xD0);
            let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32) -> u32);
            let result_6 = method_call(object_4_2 as u32, fadds(f64::from(field_ac_2), f64::from(field_d0_2)), fadds(f64::from(field_ac), f64::from(field_d0)));
            write_u8(this + 0x348, result_6 as u8);
            let field_7fbd3e5c = read_u16(((result_6.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            chosen_2 = result_6;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x8009F840`.
///
/// # Original (untabled)
/// - Address: `0x80A47EE0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_8009f840_80a47ee0(arg3: u32) -> u32 {
    call1(0x8009_F840, arg3);
    1
}

/// Calls `0x8009FE40`.
///
/// # Original (untabled)
/// - Address: `0x80A47F10` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_8009fe40_80a47f10(arg3: u32) -> u32 {
    call1(0x8009_FE40, arg3);
    1
}

/// Calls `0x800A0700`.
///
/// # Original (untabled)
/// - Address: `0x80A47F40` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800a0700_80a47f40(this: usize) -> u32 {
    let field_66c = read_u32(this + 0x66C);
    let chosen: u32;
    if field_66c == 0 {
        call1(0x800A_0700, this as u32);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Calls `0x8009FB50`.
///
/// # Original (untabled)
/// - Address: `0x80A47F80` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_8009fb50_80a47f80(arg3: u32) -> u32 {
    call1(0x8009_FB50, arg3);
    1
}

/// Calls `0x800A0150`.
///
/// # Original (untabled)
/// - Address: `0x80A47FB0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_800a0150_80a47fb0(arg3: u32) -> u32 {
    call1(0x800A_0150, arg3);
    1
}

/// Calls `0x800A02D0`.
///
/// # Original (untabled)
/// - Address: `0x80A47FE0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_800a02d0_80a47fe0(arg3: u32) -> u32 {
    call1(0x800A_02D0, arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A48010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a48010() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A48020` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80097d30_80a48020(this: usize) -> u32 {
    call1(0x8009_7D30, this as u32);
    let global = read_f32(platform::rel(0x80B2_C904usize));
    write_f32(this + 0x67C, global);
    call2(platform::rel(0x80A4_8520usize), this as u32, 1);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A48080` (`d_enemiesNP`), 488 bytes.
pub unsafe fn step_through_800b8700_80a48080(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let field_658 = read_u32(this + 0x658);
    write_u8(this + 0x6A0, 0);
    if field_658 == 1 {
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_C908usize));
        let field_b4 = read_f32(this + 0xB4);
        let field_ac = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x80B2_C90Cusize));
        let global_3 = read_f32(platform::rel(0x80B2_C910usize));
        let global_4 = read_f32(platform::rel(0x80B2_C8A4usize));
        write_f32(stack + 0x18, field_ac);
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global)));
        write_f32(stack + 0x20, field_b4);
        write_f32(stack + 0xC, global_2);
        write_f32(stack + 0x10, global_3);
        write_f32(stack + 0x14, global_4);
    } else {
        if field_658 == 0 {
            let field_b0_2 = read_f32(this + 0xB0);
            let global_5 = read_f32(platform::rel(0x80B2_C908usize));
            let field_348 = u32::from(read_u8(this + 0x348));
            let field_ac_2 = read_f32(this + 0xAC);
            let global_6 = read_f32(platform::rel(0x80B2_C8A4usize));
            write_f32(stack + 0x1C, fsubs(f64::from(field_b0_2), f64::from(global_5)));
            let field_b4_2 = read_f32(this + 0xB4);
            write_f32(stack + 0x20, field_b4_2);
            write_f32(stack + 0x18, fsubs(f64::from(field_ac_2), f64::from(global_6)));
            if field_348 == 0 {
                write_f32(stack + 0x18, fadds(f64::from(global_6), f64::from(field_ac_2)));
            }
            let global_7 = read_f32(platform::rel(0x80B2_C914usize));
            let global_8 = read_f32(platform::rel(0x80B2_C910usize));
            let global_9 = read_f32(platform::rel(0x80B2_C8A4usize));
            write_f32(stack + 0xC, global_7);
            write_f32(stack + 0x10, global_8);
            write_f32(stack + 0x14, global_9);
        } else {
            let field_b0_3 = read_f32(this + 0xB0);
            let global_10 = read_f32(platform::rel(0x80B2_C908usize));
            let field_b4_3 = read_f32(this + 0xB4);
            let field_ac_3 = read_f32(this + 0xAC);
            let global_11 = read_f32(platform::rel(0x80B2_C918usize));
            let global_12 = read_f32(platform::rel(0x80B2_C910usize));
            let global_13 = read_f32(platform::rel(0x80B2_C8A4usize));
            write_f32(stack + 0x18, field_ac_3);
            write_f32(stack + 0x1C, fsubs(f64::from(field_b0_3), f64::from(global_10)));
            write_f32(stack + 0x20, field_b4_3);
            write_f32(stack + 0xC, global_11);
            write_f32(stack + 0x10, global_12);
            write_f32(stack + 0x14, global_13);
        }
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
    let global_14 = read_f32(platform::rel(0x80B2_C8C4usize));
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_u32(stack + 0x24, 3);
    write_f32(stack + 0x28, local_20);
    write_f32(stack + 0x2C, local_24);
    write_f32(stack + 0x30, local_28);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, local_1c);
    write_f32(stack + 0x34, local_14);
    write_f32(stack + 0x38, local_18);
    write_f32(stack + 0x3C, local_1c);
    write_f32(stack + 0x40, global_14);
    write_f32(stack + 0x44, global_14);
    write_f32(stack + 0x48, global_14);
    write_f32(stack + 0x4C, global_14);
    write_f32(stack + 0x50, global_14);
    write_f32(stack + 0x54, global_14);
    write_f32(stack + 0x58, global_14);
    write_f32(stack + 0x5C, global_14);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, 0, platform::rel(0x80B2_C820u32), local_28, local_24, local_20, local_14, local_18, local_1c);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A48270` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_80168fe0_80a48270(this: usize) -> u32 {
    let field_686 = u32::from(read_u16(this + 0x686));
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_686 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x28) as usize;
        let result = call1(method_2, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method, result, platform::rel(0x80B7_0E08u32));
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
            let field_658 = read_u32(this + 0x658);
            if field_658 == 1 {
                write_u16(this + 0x102, 0);
            }
            let chosen: u32;
            if field_348 & 0xFF != 0 {
                let field_658_2 = read_u32(this + 0x658);
                let field_7f4d36e4 = read_f32(((field_658_2 << 2).wrapping_add(platform::rel(0x80B2_C91Cu32))) as usize);
                let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
                let result_3 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C91Cu32), field_7f4d36e4);
                chosen = result_3;
            } else {
                let field_658_3 = read_u32(this + 0x658);
                let field_7f4d36d0 = read_f32(((field_658_3 << 2).wrapping_add(platform::rel(0x80B2_C930u32))) as usize);
                let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
                let result_4 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C930u32), field_7f4d36d0);
                chosen = result_4;
            }
            return chosen;
        }
    }
    let chosen_2: u32;
    if field_348 != 0 {
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        if (field_102 as i32) <= 0 {
            let field_7f4d3798 = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_C868u32))) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7f4d3798 as u16);
            let field_658_4 = read_u32(this + 0x658);
            if field_658_4 == 1 {
                write_u16(this + 0x102, 0);
            }
            let chosen_3: u32;
            if field_348 & 0xFF != 0 {
                let field_658_5 = read_u32(this + 0x658);
                let field_7f4d36e4_2 = read_f32(((field_658_5 << 2).wrapping_add(platform::rel(0x80B2_C91Cu32))) as usize);
                let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
                let result_5 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C91Cu32), field_7f4d36e4_2);
                chosen_3 = result_5;
            } else {
                let field_658_6 = read_u32(this + 0x658);
                let field_7f4d36d0_2 = read_f32(((field_658_6 << 2).wrapping_add(platform::rel(0x80B2_C930u32))) as usize);
                let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
                let result_6 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C930u32), field_7f4d36d0_2);
                chosen_3 = result_6;
            }
            return chosen_3;
        }
        chosen_2 = field_348 ^ 1;
    } else {
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let chosen_4: u32;
        if (field_102_2 as i32) < 0 {
            chosen_4 = field_348 ^ 1;
        } else {
            chosen_4 = field_348;
        }
        chosen_2 = chosen_4;
    }
    let field_7f4d3798_2 = read_u16(((chosen_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_C868u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7f4d3798_2 as u16);
    let field_658_7 = read_u32(this + 0x658);
    if field_658_7 == 1 {
        write_u16(this + 0x102, 0);
    }
    let chosen_5: u32;
    if chosen_2 & 0xFF != 0 {
        let field_658_8 = read_u32(this + 0x658);
        let field_7f4d36e4_3 = read_f32(((field_658_8 << 2).wrapping_add(platform::rel(0x80B2_C91Cu32))) as usize);
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
        let result_7 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C91Cu32), field_7f4d36e4_3);
        chosen_5 = result_7;
    } else {
        let field_658_9 = read_u32(this + 0x658);
        let field_7f4d36d0_3 = read_f32(((field_658_9 << 2).wrapping_add(platform::rel(0x80B2_C930u32))) as usize);
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, u32, f32) -> u32);
        let result_8 = method_call((this + 0x584) as u32, platform::rel(0x80B2_C930u32), field_7f4d36d0_3);
        chosen_5 = result_8;
    }
    chosen_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A48B90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a48b90() {
}

/// Stores 5 fields, starting at `+0x696`.
///
/// # Original (untabled)
/// - Address: `0x80A48E00` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_696_80a48e00(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_C8C4usize));
    write_u16(this + 0x696, 0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_u8(this + 0x6A2, field_348 as u8);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A48E30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a48e30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A48F80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a48f80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A492C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a492c0() {
}

/// Writes fixed values, starting at `+0x644`.
///
/// # Original (untabled)
/// - Address: `0x80A49470` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_644_80a49470(this: usize) {
    write_u32(this + 0x644, 1);
    write_u32(this + 0x638, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49790` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49790() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A498B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a498b0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A499B0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_800a16a0_80a499b0(this: usize) -> u32 {
    call1(0x800A_16A0, this as u32);
    write_u16(this + 0x102, 0);
    write_u32(this + 0x664, 0);
    write_u32(this + 0x668, 9);
    let result_2 = call3(0x8016_6110, (this + 0x5BC) as u32, 0, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49A00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49a00() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A49A10` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80a49a10(this: usize) -> u32 {
    let field_668 = read_u32(this + 0x668);
    if field_668 != 0 {
        write_u32(this + 0x668, field_668.wrapping_sub(1));
    }
    let field_668_2 = read_u32(this + 0x668);
    if field_668_2 == 0 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_sub(0x400) as u16);
        if ((field_100.wrapping_sub(0x400) as i16 as u32) as i32) <= (0xFFFF_EAABu32 as i32) {
            write_u16(this + 0x100, 0xEAAB);
        }
        call2(0x8006_CDE0, this as u32, field_100);
        call1(0x8006_CD40, this as u32);
    }
    call1(platform::rel(0x80A4_8A80usize), this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result_4 = call1(method, (this + 0x544) as u32);
    result_4
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A49AB0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80a47cb0_80a49ab0(this: usize) -> u32 {
    call1(platform::rel(0x80A4_7CB0usize), this as u32);
    call1(0x800A_16A0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let result_3 = call3(0x8016_6110, (this + 0x5BC) as u32, 0, 0x8042_C1A4);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49B10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49b10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A49B20` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80a49b20(this: usize) -> u32 {
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_sub(0x400) as u16);
    if ((field_100.wrapping_sub(0x400) as i16 as u32) as i32) <= (0xFFFF_E000u32 as i32) {
        write_u16(this + 0x100, 0xE000);
    }
    call2(0x8006_CDE0, this as u32, field_100);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_C8A4usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, global);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result_4 = call1(method, (this + 0x544) as u32);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49BA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49ba0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49bb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A49BC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a49bc0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A49BD0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80165e70_80a49bd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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
/// - Address: `0x80A4A450` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4a530_80a4a450(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_A530usize), field_30);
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
/// - Address: `0x80A4A6A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4a6a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4A800` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_80a4a8d0_80a4a800(this: usize) -> u32 {
    call1(platform::rel(0x80A4_A8D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_C9F8usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global_2 = read_f32(platform::rel(0x80B2_C9FCusize));
    let field_7f4d3610 = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_C9F0u32))) as usize) as i16 as u32;
    let global_3 = read_f32(platform::rel(0x80B2_CA00usize));
    write_u8(this + 0x348, result_2 as u8);
    write_u16(this + 0x102, field_7f4d3610 as u16);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0xB4, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_C9B8u32), global_2);
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4fc = read_u32(this + 0x4FC);
    write_u32(this + 0x4FC, field_4fc | 0x0002_0000);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_1030u32));
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4A9C0` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80064f50_80a4a9c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_6 = read_u32(object_394 + 0x10) as usize;
    call1(method_6, (this + 0x394) as u32);
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, 0x8035_8004);
        if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394_3 + 0x28) as usize;
            let result_4 = call1(method_4, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_4 as usize) as usize;
            let method_3 = read_u32(vtable_2 + 0x14) as usize;
            let result_5 = call2(method_3, result_4, 0x8035_8084);
            if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
                let object_5ec = read_u32(this + 0x5EC) as usize;
                let method_5 = read_u32(object_5ec + 0xA0) as usize;
                call6(method_5, (this + 0x5EC) as u32, platform::rel(0x80B4_2E2Cu32), 0, (this + 0x5E0) as u32, 0, 0);
            }
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A4AAC0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a4aac0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4AAF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4aaf0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A4AB00` (`d_enemiesNP`), 244 bytes.
pub unsafe fn return_1_80a4ab00() -> u32 {
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4AB10` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_80064af0_80a4ab10(this: usize) -> u32 {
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
    let result_9 = call1(platform::rel(0x80A4_AC00usize), this as u32);
    result_9
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4AC50` (`d_enemiesNP`), 420 bytes.
pub unsafe fn step_through_800964a0_80a4ac50(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_198 = read_f32(this + 0x198);
    let global = read_f32(platform::rel(0x80B2_C9FCusize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let method_call = platform::guest_fn!(0x8009_64A0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call(this as u32, arg4, arg5 as u32, 0, field_198);
    let chosen: u32;
    if result == 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result_2 = call1(method, object_4 as u32);
        if result_2 != 0 {
            return result_2;
        }
        let field_7f4bd1f8 = read_u32((((((((u32::from(field_198 >= global)).leading_zeros()) >> 5) & 0xFF).rotate_left(2)) & 0x3FC).wrapping_add(platform::rel(0x80B4_2E08u32))) as usize);
        call5(0x8016_C890, field_7f4bd1f8, 0, (this + 0x5E0) as u32, 0, 0);
        let result_4 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
        chosen = result_4;
    } else {
        let chosen_2: u32;
        if result == 1 {
            let field_ac = read_f32(object_4 + 0xAC);
            let field_7fbd3e60 = u32::from(read_u8((((((u32::from(field_198 >= global)).leading_zeros()) >> 5) & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
            write_f32(stack + 0x10, field_ac);
            let global_2 = read_f32(platform::rel(0x80B2_C9FCusize));
            write_u32(stack + 0x24, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
            let field_b0 = read_f32(object_4 + 0xB0);
            write_u32(stack + 0x20, 0x4330_0000);
            let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_CA10usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_CA10usize) + 4)));
            let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
            let global_4 = read_f32(platform::rel(0x80B2_CA04usize));
            write_f32(stack + 0xC, global_2);
            let global_5 = read_f32(platform::rel(0x80B2_CA08usize));
            write_f32(stack + 0x14, field_b0);
            write_f32(stack + 0x18, global_5);
            write_f32(stack + 8, (f64::from(global_4) * f64::from(fsubs(local_28, global_3))) as f32);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call(platform::rel(0x80B4_2E3Cu32), 0, (stack + 0x10) as u32, 0, 0, field_b0, (f64::from(global_4) * f64::from(fsubs(local_28, global_3))) as f32, global_4, fsubs(local_28, global_3));
            call5(0x8016_C890, platform::rel(0x80B4_2E48u32), 0, (this + 0x5E0) as u32, 0, 0);
            let local_14 = read_f32(stack + 0xC);
            let local_10 = read_f32(stack + 8);
            write_f32(stack, local_10);
            write_f32(stack + 4, local_14);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
            let result_7 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, local_10);
            chosen_2 = result_7;
        } else {
            let chosen_3: u32;
            if result == 3 {
                let result_8 = call3(0x800A_1190, this as u32, object_4 as u32, 1);
                chosen_3 = result_8;
            } else {
                chosen_3 = result;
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
/// - Address: `0x80A4AE00` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_800964a0_80a4ae00(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_1a0 = read_f32(this + 0x1A0);
    let global = read_f32(platform::rel(0x80B2_C9FCusize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let method_call = platform::guest_fn!(0x8009_64A0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call(this as u32, arg4, arg5 as u32, 0, field_1a0);
    let chosen: u32;
    if result == 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result_2 = call1(method, object_4 as u32);
        if result_2 != 0 {
            return result_2;
        }
        let field_7f4bd1f8 = read_u32((((((((u32::from(field_1a0 >= global)).leading_zeros()) >> 5) & 0xFF).rotate_left(2)) & 0x3FC).wrapping_add(platform::rel(0x80B4_2E08u32))) as usize);
        call5(0x8016_C890, field_7f4bd1f8, 0, (this + 0x5E0) as u32, 0, 0);
        let result_4 = call3(0x8009_5C80, this as u32, arg4, arg5 as u32);
        chosen = result_4;
    } else {
        let chosen_2: u32;
        if result == 1 {
            let result_5 = call2(0x800A_0FB0, this as u32, object_4 as u32);
            chosen_2 = result_5;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4AEE0` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_800b8700_80a4aee0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CA20usize));
    let global_2 = read_f32(platform::rel(0x80B2_CA24usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_5e8 = read_f32(this + 0x5E8);
    let field_5e4 = read_f32(this + 0x5E4);
    let field_5e0 = read_f32(this + 0x5E0);
    let field_7f4d35e8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_CA18u32))) as usize);
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x1C, 0);
    let global_3 = read_f32(platform::rel(0x80B2_C9F8usize));
    write_u32(stack + 0x24, 0);
    write_u32(stack + 0x28, 0);
    let global_4 = read_f32(platform::rel(0x80B2_CA28usize));
    write_u32(stack + 0x2C, 0);
    let global_5 = read_f32(platform::rel(0x80B2_CA2Cusize));
    write_u32(stack + 0x30, 0);
    let global_6 = read_f32(platform::rel(0x80B2_C9FCusize));
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack + 0xC, fadds(f64::from(field_5e0), f64::from(field_7f4d35e8)));
    write_f32(stack + 0x10, fsubs(f64::from(field_5e4), f64::from(global_2)));
    write_f32(stack + 0x14, fsubs(f64::from(field_5e8), f64::from(global)));
    write_f32(stack, global_3);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_5);
    write_u32(stack + 0x18, 2);
    write_f32(stack + 0x1C, fadds(f64::from(field_5e0), f64::from(field_7f4d35e8)));
    write_f32(stack + 0x20, fsubs(f64::from(field_5e4), f64::from(global_2)));
    write_f32(stack + 0x24, fsubs(f64::from(field_5e8), f64::from(global)));
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_4);
    write_f32(stack + 0x30, global_5);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_C9B0u32), global_5, global_4, global_3, fadds(f64::from(field_5e0), f64::from(field_7f4d35e8)), fsubs(f64::from(field_5e4), f64::from(global_2)), fsubs(f64::from(field_5e8), f64::from(global)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4B2A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4b2a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4B410` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4b410() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4B730` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4b730() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4BA10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4ba10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4BBC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4bbc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4BD60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4bd60() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4BE20` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a4b0b0_80a4be20(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_C9FCusize));
    let method_call = platform::guest_fn!(platform::rel(0x80A4_B0B0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B4_2E68u32), 0, global);
    let result_2 = call1(0x800A_1470, this as u32);
    write_u32(this + 0x5CC, 0x15);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4BE70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4be70() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4BE80` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_8006cde0_80a4be80(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_348 == 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_add(0x1338) as u16);
    } else {
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104_2.wrapping_sub(0x1338) as u16);
    }
    let field_5cc = read_u32(this + 0x5CC);
    write_u32(this + 0x5CC, field_5cc.wrapping_sub(1));
    if (field_5cc.wrapping_sub(1) as i32) > 0 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x300) as u16);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_C9F8usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0xAC) as u32, global);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4BF30` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80a4b0b0_80a4bf30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_C9FCusize));
    let method_call = platform::guest_fn!(platform::rel(0x80A4_B0B0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B4_2E68u32), 0, global);
    call1(0x800A_16A0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    if field_348 == field_459 {
        write_u32(this + 0x5CC, 0x10);
        chosen = field_348;
    } else {
        write_u16(this + 0x100, 0xC000);
        write_u32(this + 0x5CC, 0x20);
        chosen = 0xFFFF_C000;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4BFB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4bfb0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4BFC0` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_8006cde0_80a4bfc0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_5cc = read_u32(this + 0x5CC);
    write_u32(this + 0x5CC, field_5cc.wrapping_sub(1));
    if (field_5cc.wrapping_sub(1) as i32) > 0 {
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
    let field_459_2 = u32::from(read_u8(this + 0x459));
    if field_459_2 == 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_add(0x1338) as u16);
    } else {
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104_2.wrapping_sub(0x1338) as u16);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_C9F8usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0xAC) as u32, global);
    result_4
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x80A4C090` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_8016c890_80a4c090(arg3: u32) -> u32 {
    let result = call5(0x8016_C890, platform::rel(0x80B4_3370u32), 0, arg3.wrapping_add(0x5E0), 0, 0);
    result
}

/// Calls `0x80A4AB10`.
///
/// # Original (untabled)
/// - Address: `0x80A4C0B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a4ab10_80a4c0b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A4_AB10usize), arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4C0C0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8016d4b0_80a4c0c0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x5EC) as u32) != 0 {
            write_u32(this + 0x5EC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5EC) as u32, 0x8032_9958);
            if ((this + 0x5EC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5EC) as u32, 0);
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

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4C180` (`d_enemiesNP`), 1620 bytes.
pub unsafe fn step_through_8015f7c0_80a4c180() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_3108usize));
    let global_2 = read_u32(platform::rel(0x80B4_310Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_3110usize));
    let global_4 = read_u32(platform::rel(0x80B4_3114usize));
    let global_5 = read_u32(platform::rel(0x80B4_3118usize));
    let global_6 = read_u32(platform::rel(0x80B4_311Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_3120usize));
    let global_8 = read_u32(platform::rel(0x80B4_3124usize));
    let global_9 = read_u32(platform::rel(0x80B4_3128usize));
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
    method_call(platform::rel(0x80B7_1030u32), platform::rel(0x80B4_3228u32), platform::rel(0x80B4_3120u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_1030usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_103Cusize), local_11c);
    write_u32(platform::rel(0x80B7_1040usize), local_120);
    write_u32(platform::rel(0x80B7_1044usize), local_124);
    write_u32(platform::rel(0x80B7_1048usize), local_110);
    write_u32(platform::rel(0x80B7_104Cusize), local_114);
    write_u32(platform::rel(0x80B7_1050usize), local_118);
    write_u32(platform::rel(0x80B7_1054usize), local_104);
    write_u32(platform::rel(0x80B7_1058usize), local_108);
    write_u32(platform::rel(0x80B7_105Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1030u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_1020u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B4_312Cusize));
    let global_11 = read_u32(platform::rel(0x80B4_3130usize));
    let global_12 = read_u32(platform::rel(0x80B4_3134usize));
    let global_13 = read_u32(platform::rel(0x80B4_3138usize));
    let global_14 = read_u32(platform::rel(0x80B4_313Cusize));
    let global_15 = read_u32(platform::rel(0x80B4_3140usize));
    let global_16 = read_u32(platform::rel(0x80B4_3144usize));
    let global_17 = read_u32(platform::rel(0x80B4_3148usize));
    let global_18 = read_u32(platform::rel(0x80B4_314Cusize));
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
    method_call(platform::rel(0x80B7_1070u32), platform::rel(0x80B4_3244u32), platform::rel(0x80B4_3144u32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_1070usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_107Cusize), local_f8);
    write_u32(platform::rel(0x80B7_1080usize), local_fc);
    write_u32(platform::rel(0x80B7_1084usize), local_100);
    write_u32(platform::rel(0x80B7_1088usize), local_ec);
    write_u32(platform::rel(0x80B7_108Cusize), local_f0);
    write_u32(platform::rel(0x80B7_1090usize), local_f4);
    write_u32(platform::rel(0x80B7_1094usize), local_e0);
    write_u32(platform::rel(0x80B7_1098usize), local_e4);
    write_u32(platform::rel(0x80B7_109Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1070u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_1060u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B4_3150usize));
    let global_20 = read_u32(platform::rel(0x80B4_3154usize));
    let global_21 = read_u32(platform::rel(0x80B4_3158usize));
    let global_22 = read_u32(platform::rel(0x80B4_315Cusize));
    let global_23 = read_u32(platform::rel(0x80B4_3160usize));
    let global_24 = read_u32(platform::rel(0x80B4_3164usize));
    let global_25 = read_u32(platform::rel(0x80B4_3168usize));
    let global_26 = read_u32(platform::rel(0x80B4_316Cusize));
    let global_27 = read_u32(platform::rel(0x80B4_3170usize));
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
    method_call(platform::rel(0x80B7_10B0u32), platform::rel(0x80B4_3260u32), platform::rel(0x80B4_3168u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_10B0usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_10BCusize), local_d4);
    write_u32(platform::rel(0x80B7_10C0usize), local_d8);
    write_u32(platform::rel(0x80B7_10C4usize), local_dc);
    write_u32(platform::rel(0x80B7_10C8usize), local_c8);
    write_u32(platform::rel(0x80B7_10CCusize), local_cc);
    write_u32(platform::rel(0x80B7_10D0usize), local_d0);
    write_u32(platform::rel(0x80B7_10D4usize), local_bc);
    write_u32(platform::rel(0x80B7_10D8usize), local_c0);
    write_u32(platform::rel(0x80B7_10DCusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_10B0u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_10A0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B4_3174usize));
    let global_29 = read_u32(platform::rel(0x80B4_3178usize));
    let global_30 = read_u32(platform::rel(0x80B4_317Cusize));
    let global_31 = read_u32(platform::rel(0x80B4_3180usize));
    let global_32 = read_u32(platform::rel(0x80B4_3184usize));
    let global_33 = read_u32(platform::rel(0x80B4_3188usize));
    let global_34 = read_u32(platform::rel(0x80B4_318Cusize));
    let global_35 = read_u32(platform::rel(0x80B4_3190usize));
    let global_36 = read_u32(platform::rel(0x80B4_3194usize));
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
    method_call(platform::rel(0x80B7_10F0u32), platform::rel(0x80B4_327Cu32), platform::rel(0x80B4_318Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_10F0usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_10FCusize), local_b0);
    write_u32(platform::rel(0x80B7_1100usize), local_b4);
    write_u32(platform::rel(0x80B7_1104usize), local_b8);
    write_u32(platform::rel(0x80B7_1108usize), local_a4);
    write_u32(platform::rel(0x80B7_110Cusize), local_a8);
    write_u32(platform::rel(0x80B7_1110usize), local_ac);
    write_u32(platform::rel(0x80B7_1114usize), local_98);
    write_u32(platform::rel(0x80B7_1118usize), local_9c);
    write_u32(platform::rel(0x80B7_111Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_10F0u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_10E0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B4_3198usize));
    let global_38 = read_u32(platform::rel(0x80B4_319Cusize));
    let global_39 = read_u32(platform::rel(0x80B4_31A0usize));
    let global_40 = read_u32(platform::rel(0x80B4_31A4usize));
    let global_41 = read_u32(platform::rel(0x80B4_31A8usize));
    let global_42 = read_u32(platform::rel(0x80B4_31ACusize));
    let global_43 = read_u32(platform::rel(0x80B4_31B0usize));
    let global_44 = read_u32(platform::rel(0x80B4_31B4usize));
    let global_45 = read_u32(platform::rel(0x80B4_31B8usize));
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
    method_call(platform::rel(0x80B7_1130u32), platform::rel(0x80B4_3298u32), platform::rel(0x80B4_31B0u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_1130usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_113Cusize), local_8c);
    write_u32(platform::rel(0x80B7_1140usize), local_90);
    write_u32(platform::rel(0x80B7_1144usize), local_94);
    write_u32(platform::rel(0x80B7_1148usize), local_80);
    write_u32(platform::rel(0x80B7_114Cusize), local_84);
    write_u32(platform::rel(0x80B7_1150usize), local_88);
    write_u32(platform::rel(0x80B7_1154usize), local_74);
    write_u32(platform::rel(0x80B7_1158usize), local_78);
    write_u32(platform::rel(0x80B7_115Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1130u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_1120u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B4_31BCusize));
    let global_47 = read_u32(platform::rel(0x80B4_31C0usize));
    let global_48 = read_u32(platform::rel(0x80B4_31C4usize));
    let global_49 = read_u32(platform::rel(0x80B4_31C8usize));
    let global_50 = read_u32(platform::rel(0x80B4_31CCusize));
    let global_51 = read_u32(platform::rel(0x80B4_31D0usize));
    let global_52 = read_u32(platform::rel(0x80B4_31D4usize));
    let global_53 = read_u32(platform::rel(0x80B4_31D8usize));
    let global_54 = read_u32(platform::rel(0x80B4_31DCusize));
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
    method_call(platform::rel(0x80B7_1170u32), platform::rel(0x80B4_32B4u32), platform::rel(0x80B4_31D4u32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_1170usize), platform::rel(0x80B4_333Cu32));
    write_u32(platform::rel(0x80B7_117Cusize), local_68);
    write_u32(platform::rel(0x80B7_1180usize), local_6c);
    write_u32(platform::rel(0x80B7_1184usize), local_70);
    write_u32(platform::rel(0x80B7_1188usize), local_5c);
    write_u32(platform::rel(0x80B7_118Cusize), local_60);
    write_u32(platform::rel(0x80B7_1190usize), local_64);
    write_u32(platform::rel(0x80B7_1194usize), local_50);
    write_u32(platform::rel(0x80B7_1198usize), local_54);
    write_u32(platform::rel(0x80B7_119Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1170u32), platform::rel(0x80A4_C7E0u32), platform::rel(0x80B7_1160u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B4_31E0usize));
    let global_56 = read_u32(platform::rel(0x80B4_31E4usize));
    let global_57 = read_u32(platform::rel(0x80B4_31E8usize));
    let global_58 = read_u32(platform::rel(0x80B4_31ECusize));
    let global_59 = read_u32(platform::rel(0x80B4_31F0usize));
    let global_60 = read_u32(platform::rel(0x80B4_31F4usize));
    let global_61 = read_u32(platform::rel(0x80B4_31F8usize));
    let global_62 = read_u32(platform::rel(0x80B4_31FCusize));
    let global_63 = read_u32(platform::rel(0x80B4_3200usize));
    write_u32(stack + 0x24, global_55);
    write_u32(stack + 0x28, global_56);
    write_u32(stack + 0x2C, global_57);
    write_u32(stack + 0x30, global_58);
    write_u32(stack + 0x34, global_59);
    write_u32(stack + 0x38, global_60);
    write_u32(stack + 0x3C, global_61);
    write_u32(stack + 0x40, global_62);
    write_u32(stack + 0x44, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_C8B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B4_31F8u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80B7_11ACu32), platform::rel(0x80B4_32D0u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_11B8usize), local_44);
    write_u32(platform::rel(0x80B7_11BCusize), local_48);
    write_u32(platform::rel(0x80B7_11C0usize), local_4c);
    write_u32(platform::rel(0x80B7_11C4usize), local_38);
    write_u32(platform::rel(0x80B7_11C8usize), local_3c);
    write_u32(platform::rel(0x80B7_11CCusize), local_40);
    write_u32(platform::rel(0x80B7_11D0usize), local_2c);
    write_u32(platform::rel(0x80B7_11D4usize), local_30);
    write_u32(platform::rel(0x80B7_11D8usize), local_34);
    write_u32(platform::rel(0x80B7_11ACusize), platform::rel(0x80B4_3308u32));
    write_u32(platform::rel(0x80B7_11DCusize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_11ACu32), platform::rel(0x80A4_C840u32), platform::rel(0x80B7_11A0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B4_3204usize));
    let global_65 = read_u32(platform::rel(0x80B4_3208usize));
    let global_66 = read_u32(platform::rel(0x80B4_320Cusize));
    let global_67 = read_u32(platform::rel(0x80B4_3210usize));
    let global_68 = read_u32(platform::rel(0x80B4_3214usize));
    let global_69 = read_u32(platform::rel(0x80B4_3218usize));
    let global_70 = read_u32(platform::rel(0x80B4_321Cusize));
    let global_71 = read_u32(platform::rel(0x80B4_3220usize));
    let global_72 = read_u32(platform::rel(0x80B4_3224usize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_C8A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B4_321Cu32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_11ECu32), platform::rel(0x80B4_32ECu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_11F8usize), local_20);
    write_u32(platform::rel(0x80B7_11FCusize), local_24);
    write_u32(platform::rel(0x80B7_1200usize), local_28);
    write_u32(platform::rel(0x80B7_1204usize), local_14);
    write_u32(platform::rel(0x80B7_1208usize), local_18);
    write_u32(platform::rel(0x80B7_120Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1210usize), local_8);
    write_u32(platform::rel(0x80B7_1214usize), local_c);
    write_u32(platform::rel(0x80B7_1218usize), local_10);
    write_u32(platform::rel(0x80B7_11ECusize), platform::rel(0x80B4_3308u32));
    write_u32(platform::rel(0x80B7_121Cusize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B7_11ECu32), platform::rel(0x80A4_C840u32), platform::rel(0x80B7_11E0u32), local_c, local_8, local_1c, local_18, local_14);
    result_18
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4C8C0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4c9a0_80a4c8c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_C9A0usize), field_30);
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
/// - Address: `0x80A4CB10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4cb10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4CBF0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_80028490_80a4cbf0(this: usize) -> u32 {
    call1(0x8002_8490, this as u32);
    let global = read_f32(platform::rel(0x80B2_CAC0usize));
    let global_2 = read_f32(platform::rel(0x80B2_CAC4usize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_u16(this + 0x104, 0x8000);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(0x802E_E510);
    let global_4 = read_f32(platform::rel(0x80B2_CAC4usize));
    let global_5 = read_f32(0x802E_E514);
    write_f32(this + 0x61C, global_3);
    write_f32(this + 0x620, fadds(f64::from(global_4), f64::from(global_5)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, 0x802E_E510, global_4, global_3);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4CCB0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a4ccb0(this: usize) -> u32 {
    let field_6cc = read_f32(this + 0x6CC);
    let field_5f8 = read_f32(this + 0x5F8);
    let global = read_f32(platform::rel(0x80B2_CACCusize));
    let global_2 = read_f32(platform::rel(0x80B2_CAC8usize));
    let chosen: u32;
    let chosen_2: f32;
    if fadds(f64::from(global), f64::from(field_5f8)) > fsubs(f64::from(field_6cc), f64::from(global_2)) {
        chosen = 1;
        chosen_2 = fsubs(f64::from(field_6cc), f64::from(global_2));
    } else {
        chosen = 0;
        chosen_2 = fadds(f64::from(global), f64::from(field_5f8));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CACCusize));
    let global_4 = read_f32(platform::rel(0x80B2_CAD0usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_5f4 = read_f32(this + 0x5F4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x164, fsubs(f64::from(field_5f4), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_b0)));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CAC0usize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CAB8u32), global_3, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs())) as f32, field_b0, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_b0)), global_4, (fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs(), fsubs(f64::from(field_6cc), f64::from(global_2)));
        return result;
    }
    let chosen_3: f32;
    if fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_b0), f64::from(global_3)))) > fsubs(f64::from(field_6cc), f64::from(global_2)) {
        chosen_3 = fsubs(f64::from(field_6cc), f64::from(global_2));
    } else {
        chosen_3 = fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_b0), f64::from(global_3))));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CACCusize));
    let global_7 = read_f32(platform::rel(0x80B2_CAD0usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5f4_2 = read_f32(this + 0x5F4);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x624, global_6);
    write_f32(this + 0x61C, fsubs(f64::from(field_5f4_2), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)));
    write_f32(this + 0x628, (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CAB8u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32, field_5f4_2, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)), (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32, global_7, (fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs(), fsubs(f64::from(field_6cc), f64::from(global_2)));
    result_2
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4CE60` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8015f4f0_80a4ce60(this: usize) -> u32 {
    let field_748 = read_u32(this + 0x748);
    if field_748 == 0 {
        let result = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0x1338, 0xC0);
        return result;
    }
    if field_748 == 1 {
        let result_2 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xFFFF_E4A8, 0xC0);
        return result_2;
    }
    if field_748 == 2 {
        let result_3 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0x7D0, 0xC0);
        return result_3;
    }
    if field_748 == 3 {
        let result_4 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xFFFF_F254, 0xC0);
        return result_4;
    }
    let result_5 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0, 0xC0);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4CEC0` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_800b8700_80a4cec0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CAD8usize));
    let global_2 = read_f32(platform::rel(0x80B2_CAC8usize));
    let field_5d4 = read_f32(this + 0x5D4);
    let field_6cc = read_f32(this + 0x6CC);
    let global_3 = read_f32(0x8035_8B6C);
    let global_4 = read_f32(platform::rel(0x80B2_CADCusize));
    let global_5 = read_f32(0x8035_8B70);
    write_u32(stack + 0x1C, 0);
    let global_6 = read_f32(platform::rel(0x80B2_CAC0usize));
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
    write_u32(stack + 0x18, 0x1001);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, (f64::from(global_2) / f64::from(global_3)) as f32);
    write_f32(stack + 0x10, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6cc), f64::from(global_2))), f64::from(fsubs(f64::from(field_5d4), f64::from(global))))) / f64::from(global_5)) as f32).abs());
    write_f32(stack + 0x14, global_4);
    write_f32(stack, field_ac);
    write_f32(stack + 4, fsubs(f64::from(field_5d4), f64::from(global)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_5d4), f64::from(global)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, (f64::from(global_2) / f64::from(global_3)) as f32);
    write_f32(stack + 0x2C, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6cc), f64::from(global_2))), f64::from(fsubs(f64::from(field_5d4), f64::from(global))))) / f64::from(global_5)) as f32).abs());
    write_f32(stack + 0x30, global_4);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CAB8u32), global_4, field_ac, field_b4, (f64::from(global_2) / f64::from(global_3)) as f32, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6cc), f64::from(global_2))), f64::from(fsubs(f64::from(field_5d4), f64::from(global))))) / f64::from(global_5)) as f32).abs(), fsubs(f64::from(field_5d4), f64::from(global)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A4D000` (`d_enemiesNP`), 36 bytes.
pub unsafe fn test_state_80a4d000(this: usize) -> u32 {
    let field_748 = read_u32(this + 0x748);
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_748 != 1 {
        if field_748 != 3 {
            return field_348 ^ 1;
        }
    }
    (field_348 ^ 1) | 2
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A4D030` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a4d030(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8015_2480, arg4, (stack + 0x18) as u32);
    let field_5e8 = read_f32(this + 0x5E8);
    let field_ac = read_f32(this + 0xAC);
    let local_2c = read_f32(stack + 0x24);
    let local_3c = read_f32(stack + 0x34);
    let local_4c = read_f32(stack + 0x44);
    let field_5ec = read_f32(this + 0x5EC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, local_2c);
    write_f32(this + 0xAC, fsubs(f64::from(local_2c), f64::from(fsubs(f64::from(field_5e8), f64::from(field_ac)))));
    let local_3c_2 = read_f32(stack + 0x34);
    let local_2c_2 = read_f32(stack + 0x24);
    let local_4c_2 = read_f32(stack + 0x44);
    write_f32(stack + 0x10, local_3c);
    write_f32(this + 0xB0, fsubs(f64::from(local_3c_2), f64::from(fsubs(f64::from(field_5ec), f64::from(field_b0)))));
    write_f32(stack + 0x14, local_4c);
    write_f32(stack, local_2c_2);
    write_f32(stack + 4, local_3c_2);
    write_f32(stack + 8, local_4c_2);
    result
}

/// Calls `0x80028D90`.
///
/// # Original (untabled)
/// - Address: `0x80A4D0C0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn call_80028d90_80a4d0c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_CAC0usize));
    let method_call = platform::guest_fn!(0x8002_8D90, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    write_u16(this + 0x6B4, 0);
    write_u16(this + 0x6B6, 0);
    write_u16(this + 0x6B8, 0);
    write_u16(this + 0x6BA, 0);
    write_u16(this + 0x6BC, 0);
    write_u16(this + 0x6BE, 0);
    write_u16(this + 0x6C0, 0);
    write_u16(this + 0x6C2, 0);
    write_u16(this + 0x6C4, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4D120` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4d120() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D130` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80162d00_80a4d130(this: usize) -> u32 {
    let field_36c = u32::from(read_u8(this + 0x36C));
    let chosen: u32;
    if field_36c == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, 0x8035_80C4);
        chosen = result;
    } else {
        let field_368 = read_u32(this + 0x368);
        let result_2 = call1(0x8016_2D00, field_368);
        let chosen_2: u32;
        if result_2 != 0 {
            let field_ac = read_f32(result_2.wrapping_add(0xAC) as usize);
            let field_ac_2 = read_f32(this + 0xAC);
            let field_7f4d3520 = read_u16((((((u32::from(field_ac >= field_ac_2)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_add(platform::rel(0x80B2_CAE0u32))) as usize) as i16 as u32;
            let method_call = platform::guest_fn!(0x8015_F4F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x102) as u32, field_7f4d3520, 0x2000, field_ac);
            call5(0x8015_F200, (this + 0x75A) as u32, 0x3000, 2, 0x1000, 0x100);
            let field_dc = read_f32(this + 0xDC);
            let field_75a = read_u16(this + 0x75A) as i16 as u32;
            let global = read_f32(platform::rel(0x80B2_CAE4usize));
            let global_2 = read_f32(platform::rel(0x80B2_CAE8usize));
            write_u16(this + 0x6B4, field_75a as u16);
            write_u16(this + 0x6BA, (0u32.wrapping_sub((field_75a as i32 >> 1) as u32)) as u16);
            write_u16(this + 0x6BC, (0u32.wrapping_sub((field_75a as i32 >> 2) as u32)) as u16);
            write_u16(this + 0x6BE, 0u32.wrapping_sub(field_75a) as u16);
            write_u16(this + 0x6C0, (0u32.wrapping_sub((field_75a as i32 >> 1) as u32)) as u16);
            let chosen_3: f32;
            if fsubs(f64::from(field_dc), f64::from(global)) < global_2 {
                chosen_3 = global_2;
            } else {
                chosen_3 = fsubs(f64::from(field_dc), f64::from(global));
            }
            write_f32(this + 0xDC, chosen_3);
            write_f32(this + 0xE0, chosen_3);
            write_f32(this + 0xE4, chosen_3);
            chosen_2 = 0u32.wrapping_sub(field_75a);
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x8002D0C0`.
///
/// # Original (untabled)
/// - Address: `0x80A4D250` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8002d0c0_80a4d250(arg3: u32) -> u32 {
    let result = call1(0x8002_D0C0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D260` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c330_80a4d260(arg3: u32) -> u32 {
    call1(0x8008_C330, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x600));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D2A0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c380_80a4d2a0(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x600));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4D2E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4d2e0() {
}

/// Calls `0x800A0DC0`.
///
/// # Original (untabled)
/// - Address: `0x80A4D2F0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800a0dc0_80a4d2f0(arg3: u32) -> u32 {
    call2(0x800A_0DC0, arg3, 0);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A4D320` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a4d320() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A4D330` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a4d330() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A4D340` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a4d340() -> u32 {
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A4D350` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a4d350() -> u32 {
    1
}

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80A4D360` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80096240_80a4d360(arg3: u32) -> u32 {
    let result = call2(0x8009_6240, arg3, arg3.wrapping_add(0xAC));
    result ^ 1
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A4D390` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a4d390(this: usize) {
    write_u32(this + 0x6A8, 1);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D3A0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800283d0_80a4d3a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8002_83D0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D400` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a4d5f0_80a4d400() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_3680usize));
    let global_2 = read_u32(platform::rel(0x80B4_3684usize));
    let global_3 = read_u32(platform::rel(0x80B4_3688usize));
    let global_4 = read_u32(platform::rel(0x80B4_368Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_3690usize));
    let global_6 = read_u32(platform::rel(0x80B4_3694usize));
    let global_7 = read_u32(platform::rel(0x80B4_3698usize));
    let global_8 = read_u32(platform::rel(0x80B4_369Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_36A0usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_D5F0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_3698u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_122Cu32), platform::rel(0x80B4_36A4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1238usize), local_20);
    write_u32(platform::rel(0x80B7_123Cusize), local_24);
    write_u32(platform::rel(0x80B7_1240usize), local_28);
    write_u32(platform::rel(0x80B7_1244usize), local_14);
    write_u32(platform::rel(0x80B7_1248usize), local_18);
    write_u32(platform::rel(0x80B7_124Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1250usize), local_8);
    write_u32(platform::rel(0x80B7_1254usize), local_c);
    write_u32(platform::rel(0x80B7_1258usize), local_10);
    write_u32(platform::rel(0x80B7_122Cusize), platform::rel(0x80B4_36CCu32));
    write_u32(platform::rel(0x80B7_125Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_122Cu32), platform::rel(0x80A4_D590u32), platform::rel(0x80B7_1220u32), platform::rel(0x80B4_36CCu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A4D530` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a4d530(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4D600` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4d6e0_80a4d600(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_D6E0usize), field_30);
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
/// - Address: `0x80A4D850` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4d850(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D930` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_80028490_80a4d930(this: usize) -> u32 {
    call1(0x8002_8490, this as u32);
    let global = read_f32(platform::rel(0x80B2_CAFCusize));
    let global_2 = read_f32(platform::rel(0x80B2_CAF8usize));
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global);
    write_u16(this + 0x104, 0x4000);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global_2);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(platform::rel(0x80B2_CB00usize));
    let global_4 = read_f32(0x802E_E514);
    let global_5 = read_f32(0x802E_E510);
    write_f32(this + 0x620, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(this + 0x61C, fadds(f64::from(global_3), f64::from(global_5)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, fadds(f64::from(global_3), f64::from(global_4)), global_3);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4D9F0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a4d9f0(this: usize) -> u32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let field_5f4 = read_f32(this + 0x5F4);
    let global = read_f32(platform::rel(0x80B2_CB08usize));
    let global_2 = read_f32(platform::rel(0x80B2_CB04usize));
    let chosen: u32;
    let chosen_2: f32;
    if fadds(f64::from(global), f64::from(field_5f4)) > fsubs(f64::from(field_6c8), f64::from(global_2)) {
        chosen = 1;
        chosen_2 = fsubs(f64::from(field_6c8), f64::from(global_2));
    } else {
        chosen = 0;
        chosen_2 = fadds(f64::from(global), f64::from(field_5f4));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CB08usize));
    let global_4 = read_f32(platform::rel(0x80B2_CB0Cusize));
    let field_5f8 = read_f32(this + 0x5F8);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x170, global_3);
    write_f32(this + 0x168, fsubs(f64::from(field_5f8), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_ac)));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CAFCusize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CAF0u32), global_3, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_ac)), (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs())) as f32, fsubs(f64::from(field_5f8), f64::from(field_b0)), (fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs(), (fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs(), fsubs(f64::from(field_6c8), f64::from(global_2)));
        return result;
    }
    let chosen_3: f32;
    if fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_ac), f64::from(global_3)))) > fsubs(f64::from(field_6c8), f64::from(global_2)) {
        chosen_3 = fsubs(f64::from(field_6c8), f64::from(global_2));
    } else {
        chosen_3 = fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_ac), f64::from(global_3))));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CB08usize));
    let global_7 = read_f32(platform::rel(0x80B2_CB0Cusize));
    let field_5f8_2 = read_f32(this + 0x5F8);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x628, global_6);
    write_f32(this + 0x61C, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)));
    write_f32(this + 0x624, (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CAF0u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32, (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32, global_7, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)), field_5f8_2, (fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs(), fsubs(f64::from(field_6c8), f64::from(global_2)));
    result_2
}

/// Calls `0x80064740`.
///
/// # Original (untabled)
/// - Address: `0x80A4DB00` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_80064740_80a4db00(arg3: u32) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4740, arg3, stack as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 1;
    } else {
        let local_8 = read_f32(stack);
        let global = read_f32(platform::rel(0x80B2_CB10usize));
        let chosen_2: u32;
        if local_8 > global {
            chosen_2 = 3;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Reads the field at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80A4DB60` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_348_80a4db60(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    (field_348 << 1) | 1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4DB70` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_8015f4f0_80a4db70(this: usize) -> u32 {
    let field_748 = read_u32(this + 0x748);
    if field_748 == 3 {
        let result = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xFFFF_E4A8, 0x100);
        return result;
    }
    if field_748 == 1 {
        let result_2 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xFFFF_DF00, 0x100);
        return result_2;
    }
    let result_3 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0, 0x100);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4DBB0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b8700_80a4dbb0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CB1Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CB14usize));
    let field_5d0 = read_f32(this + 0x5D0);
    let field_6c8 = read_f32(this + 0x6C8);
    let global_3 = read_f32(platform::rel(0x80B2_CB18usize));
    let global_4 = read_f32(0x8035_8B78);
    let global_5 = read_f32(0x8035_8B7C);
    let global_6 = read_f32(platform::rel(0x80B2_CB04usize));
    write_u32(stack + 0x1C, 0);
    let global_7 = read_f32(platform::rel(0x80B2_CB0Cusize));
    write_u32(stack + 0x20, 0);
    let global_8 = read_f32(platform::rel(0x80B2_CB20usize));
    write_u32(stack + 0x24, 0);
    let global_9 = read_f32(platform::rel(0x80B2_CAFCusize));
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
    write_u32(stack + 0x18, 0x1002);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 0xC, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6c8), f64::from(global_3))), f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x10, (f64::from(global_6) / f64::from(global_5)) as f32);
    write_f32(stack + 0x14, global);
    write_f32(stack, (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))), f64::from(fsubs(f64::from(field_6c8), f64::from(global_3)))))) as f32);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))), f64::from(fsubs(f64::from(field_6c8), f64::from(global_3)))))) as f32);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6c8), f64::from(global_3))), f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x2C, (f64::from(global_6) / f64::from(global_5)) as f32);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global_9);
    write_f32(stack + 0x38, global_9);
    write_f32(stack + 0x3C, global_9);
    write_f32(stack + 0x40, global_9);
    write_f32(stack + 0x44, global_9);
    write_f32(stack + 0x48, global_9);
    write_f32(stack + 0x4C, global_9);
    write_f32(stack + 0x50, global_9);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CAF0u32), (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))), f64::from(fsubs(f64::from(field_6c8), f64::from(global_3)))))) as f32, fsubs(f64::from(field_b0), f64::from(global_8)), global_8, global, (f64::from(global_6) / f64::from(global_5)) as f32, field_b4, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6c8), f64::from(global_3))), f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))))) / f64::from(global_4)) as f32).abs(), fsubs(f64::from(field_6c8), f64::from(global_3)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A4DD10` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a4dd10(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8015_2480, arg4, (stack + 0x18) as u32);
    let field_5e8 = read_f32(this + 0x5E8);
    let field_ac = read_f32(this + 0xAC);
    let local_2c = read_f32(stack + 0x24);
    let local_3c = read_f32(stack + 0x34);
    let local_4c = read_f32(stack + 0x44);
    let field_5ec = read_f32(this + 0x5EC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, local_2c);
    write_f32(this + 0xAC, fsubs(f64::from(local_2c), f64::from(fsubs(f64::from(field_5e8), f64::from(field_ac)))));
    let local_3c_2 = read_f32(stack + 0x34);
    let local_2c_2 = read_f32(stack + 0x24);
    let local_4c_2 = read_f32(stack + 0x44);
    write_f32(stack + 0x10, local_3c);
    write_f32(this + 0xB0, fsubs(f64::from(local_3c_2), f64::from(fsubs(f64::from(field_5ec), f64::from(field_b0)))));
    write_f32(stack + 0x14, local_4c);
    write_f32(stack, local_2c_2);
    write_f32(stack + 4, local_3c_2);
    write_f32(stack + 8, local_4c_2);
    result
}

/// Writes fixed values, starting at `+0x6B4`.
///
/// # Original (untabled)
/// - Address: `0x80A4DDA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_6b4_80a4dda0(this: usize) {
    write_u16(this + 0x6B4, 0);
    write_u16(this + 0x6B6, 0);
    write_u16(this + 0x6B8, 0);
    write_u16(this + 0x6BA, 0);
    write_u16(this + 0x6BC, 0);
    write_u16(this + 0x6BE, 0);
    write_u16(this + 0x6C0, 0);
    write_u16(this + 0x6C2, 0);
    write_u16(this + 0x6C4, 0);
    write_u16(this + 0x102, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4DDD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4ddd0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4DDE0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80162d00_80a4dde0(this: usize) -> u32 {
    let field_36c = u32::from(read_u8(this + 0x36C));
    let chosen: u32;
    if field_36c == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, 0x8035_80C4);
        chosen = result;
    } else {
        let field_368 = read_u32(this + 0x368);
        let result_2 = call1(0x8016_2D00, field_368);
        let chosen_2: u32;
        if result_2 != 0 {
            call3(0x8015_F4F0, (this + 0x102) as u32, 0xFFFF_C000, 0x1000);
            call3(0x8015_F4F0, (this + 0x6B4) as u32, 0x1000, 0x200);
            call3(0x8015_F4F0, (this + 0x6BE) as u32, 0x5800, 0xC00);
            let field_dc = read_f32(this + 0xDC);
            let global = read_f32(platform::rel(0x80B2_CB24usize));
            let global_2 = read_f32(platform::rel(0x80B2_CB28usize));
            let chosen_3: f32;
            if fsubs(f64::from(field_dc), f64::from(global)) < global_2 {
                chosen_3 = global_2;
            } else {
                chosen_3 = fsubs(f64::from(field_dc), f64::from(global));
            }
            write_f32(this + 0xDC, chosen_3);
            write_f32(this + 0xE0, chosen_3);
            write_f32(this + 0xE4, chosen_3);
            chosen_2 = platform::rel(0x80B3_0000u32);
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}
