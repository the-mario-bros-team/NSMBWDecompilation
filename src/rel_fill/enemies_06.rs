//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE9200` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_8006cde0_80ae9200(this: usize) -> u32 {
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
    let field_7f4ceed4 = read_u16(((field_459_2 << 1).wrapping_add(platform::rel(0x80B3_112Cu32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7f4ceed4) as u16);
    call3(0x8006_CDE0, this as u32, platform::rel(0x80B3_112Cu32), field_102);
    call1(0x8009_55F0, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result_3 = call1(method, (this + 0x544) as u32);
    result_3
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AE92A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80ae92a0(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x148));
    result
}

/// Calls `0x800A1B90`.
///
/// # Original (untabled)
/// - Address: `0x80AE92B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1b90_80ae92b0(arg3: u32) -> u32 {
    let result = call1(0x800A_1B90, arg3);
    result
}

/// Calls `0x80AE9200`.
///
/// # Original (untabled)
/// - Address: `0x80AE92C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ae9200_80ae92c0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AE_9200usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE92D0` (`d_enemiesNP`), 328 bytes.
pub unsafe fn step_through_80162d00_80ae92d0(this: usize) -> u32 {
    let field_368 = read_u32(this + 0x368);
    let result = call1(0x8016_2D00, field_368);
    let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method, result);
    let field_0 = u32::from(read_u8(result_2 as usize));
    write_u8(this + 0x38D, field_0 as u8);
    let result_3 = call2(platform::rel(0x80AE_7160usize), this as u32, (this + 0xAC) as u32);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    if result_3 == 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_e8 = read_f32(result.wrapping_add(0xE8) as usize);
        let global = read_f32(platform::rel(0x80B3_0FE8usize));
        let field_7f4ceed0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1130u32))) as usize);
        let global_2 = read_f32(platform::rel(0x80B3_0FD8usize));
        write_f32(this + 0xEC, global);
        let global_3 = read_f32(platform::rel(0x80B3_1130usize));
        write_f32(this + 0xF0, global_2);
        write_f32(this + 0xE8, fadds(f64::from(field_7f4ceed0), f64::from(field_e8)));
        if !((fadds(f64::from(field_7f4ceed0), f64::from(field_e8))).abs() < global_3) {
            let field_348_2 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e5c = read_u16(((field_348_2 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            write_u16(this + 0x460, 5);
            write_u8(this + 0x462, 0);
            write_u32(this + 0xE58, 0x3C);
            let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_4 = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_0F78u32), 0, 0, 0, (fadds(f64::from(field_7f4ceed0), f64::from(field_e8))).abs(), (fadds(f64::from(field_7f4ceed0), f64::from(field_e8))).abs(), field_7f4ceed0, fadds(f64::from(field_7f4ceed0), f64::from(field_e8)));
            return result_4;
        }
        write_f32(this + 0xE8, field_7f4ceed0);
        chosen = (fadds(f64::from(field_7f4ceed0), f64::from(field_e8))).abs();
        chosen_2 = (fadds(f64::from(field_7f4ceed0), f64::from(field_e8))).abs();
        chosen_3 = field_7f4ceed0;
    } else {
        let field_348_3 = u32::from(read_u8(this + 0x348));
        let field_e8_2 = read_f32(result.wrapping_add(0xE8) as usize);
        let global_4 = read_f32(platform::rel(0x80B3_0FD8usize));
        let field_7f4ceec8 = read_f32(((field_348_3 << 2).wrapping_add(platform::rel(0x80B3_1138u32))) as usize);
        write_f32(this + 0xEC, global_4);
        let global_5 = read_f32(platform::rel(0x80B3_1138usize));
        write_f32(this + 0xF0, global_4);
        write_f32(this + 0xE8, fadds(f64::from(field_7f4ceec8), f64::from(field_e8_2)));
        if (fadds(f64::from(field_7f4ceec8), f64::from(field_e8_2))).abs() < global_5 {
            write_f32(this + 0xE8, field_7f4ceec8);
        }
        chosen = (fadds(f64::from(field_7f4ceec8), f64::from(field_e8_2))).abs();
        chosen_2 = (fadds(f64::from(field_7f4ceec8), f64::from(field_e8_2))).abs();
        chosen_3 = field_7f4ceec8;
    }
    let field_348_4 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e5c_2 = read_u16(((field_348_4 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c_2 as u16);
    write_u16(this + 0x460, 5);
    write_u8(this + 0x462, 0);
    write_u32(this + 0xE58, 0x3C);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_0F78u32), 0, 0, 0, chosen, chosen_2, chosen_3);
    result_5
}

/// Writes fixed values, starting at `+0x36C`.
///
/// # Original (untabled)
/// - Address: `0x80AE9420` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_36c_80ae9420(this: usize) {
    write_u8(this + 0x36C, 0);
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80AE96E0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800a7e90_80ae96e0(this: usize) -> u32 {
    let result = call1(0x800A_7E90, this as u32);
    write_u32(this + 0xEB8, 0);
    write_u32(this + 0xEB4, 0);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80AE9720` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80ae9720(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE9900` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80166a70_80ae9900(arg3: u32, arg4: u32) {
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEA630` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80aea710_80aea630(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AE_A710usize), field_30);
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
/// - Address: `0x80AEA880` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aea880(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEAB10` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80064d10_80aeab10(this: usize) -> u32 {
    let field_82c = read_u32(this + 0x82C);
    if field_82c != 0 {
        call2(0x8006_4D10, this as u32, 0);
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x80AE_B330usize), this as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AEAB70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aeab70() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AEAB80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aeab80() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEB430` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aeb430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEB440` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aeb440() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEB710` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80aeb710(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEB770` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80aeb770() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_11C0usize));
    let global_2 = read_u32(platform::rel(0x80B6_11CCusize));
    let global_3 = read_u32(platform::rel(0x80B6_11C4usize));
    let global_4 = read_u32(platform::rel(0x80B6_11C8usize));
    let global_5 = read_u32(platform::rel(0x80B6_11D0usize));
    let global_6 = read_u32(platform::rel(0x80B6_11D4usize));
    let global_7 = read_u32(platform::rel(0x80B6_11D8usize));
    let global_8 = read_u32(platform::rel(0x80B6_11DCusize));
    let global_9 = read_u32(platform::rel(0x80B6_11E0usize));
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
    method_call(platform::rel(0x80B7_7590u32), platform::rel(0x80B6_11E4u32), platform::rel(0x80B6_11D8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7590usize), platform::rel(0x80B6_1208u32));
    write_u32(platform::rel(0x80B7_759Cusize), local_20);
    write_u32(platform::rel(0x80B7_75A0usize), local_24);
    write_u32(platform::rel(0x80B7_75A4usize), local_28);
    write_u32(platform::rel(0x80B7_75A8usize), local_14);
    write_u32(platform::rel(0x80B7_75ACusize), local_18);
    write_u32(platform::rel(0x80B7_75B0usize), local_1c);
    write_u32(platform::rel(0x80B7_75B4usize), local_8);
    write_u32(platform::rel(0x80B7_75B8usize), local_c);
    write_u32(platform::rel(0x80B7_75BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_7590u32), platform::rel(0x80AE_B880u32), platform::rel(0x80B7_7580u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEB8E0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aeb8e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AEB970` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aeb970(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AEBB50` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80aebb50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AEBCA0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn destroy_80aebca0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AEBD30` (`d_enemiesNP`), 140 bytes.
pub unsafe fn destroy_80aebd30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEBDC0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8007f810_80aebdc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x604), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x5A4), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x524) != 0 {
            if arg3.wrapping_add(0x524) != 0 {
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x57C) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                        }
                    }
                }
                if arg3.wrapping_add(0x528) != 0 {
                    if arg3.wrapping_add(0x528) != 0 {
                        if arg3.wrapping_add(0x540) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x540), 0);
                        }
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

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEBE90` (`d_enemiesNP`), 768 bytes.
pub unsafe fn step_through_800690c0_80aebe90(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    write_u32(stack + 0x48, 0x4330_0000);
    write_u32(stack + 0x50, 0x4330_0000);
    call5(0x8006_90C0, (this + 0x5A4) as u32, 0x8000, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x80B6_1260u32), platform::rel(0x80B6_124Cu32));
    write_u32(this + 0x5C0, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x5C0) as u32, platform::rel(0x80B6_1260u32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x5C4) as u32, stack as u32, (this + 0x5A4) as u32, 0x20, 1, 0);
    call2(platform::rel(0x80AE_C4E0usize), this as u32, (this + 0x5C4) as u32);
    call1(0x8006_90E0, (this + 0x5A4) as u32);
    let field_4 = read_u32(this + 4);
    let global_3 = read_f32(platform::rel(0x80B3_11D8usize));
    write_u32(stack + 0x4C, (field_4 >> 16) & 0xF);
    let global_4 = read_f32(platform::rel(0x80B3_11C4usize));
    write_u32(stack + 0x54, (field_4 >> 20) & 0xF);
    let local_50 = f64::from_bits((u64::from(read_u32(stack + 0x48)) << 32) | u64::from(read_u32(stack + 0x48 + 4)));
    let local_58 = f64::from_bits((u64::from(read_u32(stack + 0x50)) << 32) | u64::from(read_u32(stack + 0x50 + 4)));
    write_u32(stack + 0x4C, (field_4 >> 8) & 0xF);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_11E8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_11E8usize) + 4)));
    let local_50_2 = f64::from_bits((u64::from(read_u32(stack + 0x48)) << 32) | u64::from(read_u32(stack + 0x48 + 4)));
    write_u32(stack + 0x54, (field_4 >> 12) & 0xF);
    let global_6 = read_f32(platform::rel(0x80B3_11CCusize));
    let local_58_2 = f64::from_bits((u64::from(read_u32(stack + 0x50)) << 32) | u64::from(read_u32(stack + 0x50 + 4)));
    let field_ac = read_f32(this + 0xAC);
    let global_7 = read_f32(platform::rel(0x80B3_11C8usize));
    write_f32(this + 0xB4, global_4);
    let field_b0 = read_f32(this + 0xB0);
    let global_8 = read_f32(platform::rel(0x80B3_11D0usize));
    let global_9 = read_f32(platform::rel(0x80B3_11D4usize));
    let local_2c = read_f32(stack + 0x24);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(fsubs(local_50, global_5))));
    let global_10 = read_f32(platform::rel(0x80B3_11DCusize));
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(fsubs(local_58, global_5))));
    let global_11 = read_f32(platform::rel(0x80B3_11E0usize));
    write_f32(this + 0x6F4, fadds(f64::from(field_ac), f64::from(fsubs(local_50, global_5))));
    write_f32(this + 0x6F8, fsubs(f64::from(field_b0), f64::from(fsubs(local_58, global_5))));
    write_f32(this + 0x6FC, global_4);
    write_f32(this + 0xB8, fadds(f64::from(field_ac), f64::from(fsubs(local_50, global_5))));
    write_f32(this + 0xBC, fsubs(f64::from(field_b0), f64::from(fsubs(local_58, global_5))));
    write_f32(this + 0xC0, global_4);
    write_f32(this + 0xDC, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_50_2, global_5))))) as f32);
    write_f32(this + 0xE0, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_58_2, global_5))))) as f32);
    write_f32(this + 0xE4, local_2c);
    write_f32(this + 0xD0, (f64::from(global_9) * f64::from((f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_50_2, global_5))))) as f32)) as f32);
    write_f32(this + 0xD4, (f64::from(global_8) * f64::from((f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_58_2, global_5))))) as f32)) as f32);
    write_f32(this + 0xD8, global_3);
    write_f32(this + 0x700, global_3);
    write_f32(this + 0x704, global_3);
    write_f32(this + 0x708, global_3);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_3);
    write_f32(stack + 0x30, global_10);
    write_f32(stack + 0x34, global_11);
    write_u32(stack + 0x38, platform::rel(0x80AE_C3B0u32));
    write_u32(stack + 0x3C, platform::rel(0x80AE_C400u32));
    write_u32(stack + 0x40, platform::rel(0x80AE_C450u32));
    write_f32(stack + 0x10, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_50_2, global_5))))) as f32);
    write_f32(stack + 0x14, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_58_2, global_5))))) as f32);
    write_f32(stack + 0x18, local_2c);
    write_f32(stack + 0x1C, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_50_2, global_5))))) as f32);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(stack + 0x20, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_58_2, global_5))))) as f32);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, this as u32, (stack + 0x28) as u32, 3, field_38f, (stack + 0x10) as u32, platform::rel(0x80AE_C400u32), platform::rel(0x80AE_C3B0u32), global_10, global_3, local_2c, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_58_2, global_5))))) as f32, (f64::from(global_7) * f64::from(fadds(f64::from(global_6), f64::from(fsubs(local_50_2, global_5))))) as f32, global_4, fsubs(f64::from(field_b0), f64::from(fsubs(local_58, global_5))), fadds(f64::from(field_ac), f64::from(fsubs(local_50, global_5))));
    call1(0x8007_F900, (this + 0x604) as u32);
    let field_4_2 = read_u32(this + 4);
    let global_12 = read_f32(platform::rel(0x80B3_11D8usize));
    let global_13 = read_f32(platform::rel(0x80B3_11E4usize));
    let field_d4 = read_f32(this + 0xD4);
    let field_d0 = read_f32(this + 0xD0);
    write_f32(this + 0xE8, global_12);
    write_f32(this + 0xEC, global_12);
    write_f32(this + 0xF0, global_12);
    write_f32(this + 0x114, global_12);
    write_f32(this + 0x320, field_d0);
    write_f32(this + 0x324, field_d4);
    write_f32(this + 0x318, global_13);
    write_f32(this + 0x31C, global_13);
    if (field_4_2 >> 24) & 0xF == 1 {
        write_u8(this + 0x720, 1);
    } else {
        write_u8(this + 0x720, 0);
    }
    let global_14 = read_f32(platform::rel(0x80B3_11D8usize));
    write_f32(this + 0x70C, global_14);
    write_u8(this + 0x722, 0);
    write_u8(this + 0x726, 0);
    write_f32(this + 0x710, global_14);
    write_u8(this + 0x723, 0);
    write_u8(this + 0x727, 0);
    write_f32(this + 0x714, global_14);
    write_u8(this + 0x724, 0);
    write_u8(this + 0x728, 0);
    write_f32(this + 0x718, global_14);
    write_u8(this + 0x725, 0);
    write_u8(this + 0x729, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_75D0u32), global_12, field_d0, field_d4);
    let field_b4 = read_f32(this + 0xB4);
    let field_c0 = read_f32(this + 0xC0);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    write_f32(this + 0x6F0, fsubs(f64::from(field_b4), f64::from(field_c0)));
    write_f32(this + 0x6EC, fsubs(f64::from(field_b0_2), f64::from(field_bc)));
    write_f32(this + 0x6E8, fsubs(f64::from(field_ac_2), f64::from(field_b8)));
    write_f32(stack + 0xC, fsubs(f64::from(field_b4), f64::from(field_c0)));
    write_f32(stack + 8, fsubs(f64::from(field_b0_2), f64::from(field_bc)));
    write_f32(stack + 4, fsubs(f64::from(field_ac_2), f64::from(field_b8)));
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AEC190` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80aec190(this: usize) -> u32 {
    let object_524 = read_u32(this + 0x524) as usize;
    let method = read_u32(object_524 + 0x18) as usize;
    let result = call1(method, (this + 0x524) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AEC1A0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_18_80aec1a0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80AEC2B0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_10_80aec2b0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEC2D0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_801c0bd0_80aec2d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_d8 = read_f32(this + 0xD8);
    let field_b0 = read_f32(this + 0xB0);
    let field_d4 = read_f32(this + 0xD4);
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_b0), f64::from(field_d4)), fadds(f64::from(field_b4), f64::from(field_d8)), field_b0);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x5C4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x5C4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x5C4) as u32, 0);
    let object_5c4 = read_u32(this + 0x5C4) as usize;
    let method = read_u32(object_5c4 + 0x14) as usize;
    call1(method, (this + 0x5C4) as u32);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80AEC380` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80aec380(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x604));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEC3B0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80056370_80aec3b0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_6ec = read_f32(this + 0x6EC);
    let global = read_f32(platform::rel(0x80B3_11D8usize));
    if field_6ec > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_6ec);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_6ec);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEC400` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80056370_80aec400(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_6ec = read_f32(this + 0x6EC);
    let global = read_f32(platform::rel(0x80B3_11D8usize));
    if field_6ec < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_6ec);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_6ec);
    result_2
}

/// Writes fixed values, starting at `+0x71C`.
///
/// # Original (untabled)
/// - Address: `0x80AEC790` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_71c_80aec790(this: usize) {
    write_u32(this + 0x71C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEC7A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aec7a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEC8D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aec8d0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AEC970` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_c_80aec970(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEC990` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80aec990(this: usize) -> u32 {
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
/// - Address: `0x80AECA00` (`d_enemiesNP`), 24 bytes.
pub unsafe fn get_7c_80aeca00(this: usize) -> u32 {
    let field_7c = read_u32(this + 0x7C);
    ((((this + 0x40) as u32).wrapping_sub(field_7c)).leading_zeros()) >> 5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AECA20` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80aeca20(this: usize) -> u32 {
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
/// - Address: `0x80AECA80` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_28_80aeca80(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80AECAA0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_2c_80aecaa0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AECAC0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn call_slot_c_80aecac0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80AECB20` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80aecb20(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AECB30` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_28_80aecb30(this: usize) -> u32 {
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
/// - Address: `0x80AECB50` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80aecb50(this: usize) -> u32 {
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
/// - Address: `0x80AECB70` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_30_80aecb70(this: usize) -> u32 {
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
/// - Address: `0x80AECB90` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_1c_80aecb90(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x1C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AECBB0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_18_80aecbb0(this: usize) -> u32 {
    write_u32(this + 0x7C, (this + 0x40) as u32);
    let object_40 = read_u32(this + 0x40) as usize;
    let method = read_u32(object_40 + 0x18) as usize;
    let result = call1(method, (this + 0x40) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80AECBD0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_20_80aecbd0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80AECBF0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_24_80aecbf0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x24) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AECC10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80aecc10(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x28) as usize;
    let result = call1(method, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AECC20` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80aecc20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80AECC30` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_10_80aecc30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AECC40` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80aecc40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AECC50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80aecc50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80AECC60` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80aecc60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80AECC70` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_20_80aecc70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80AECC80` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_24_80aecc80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AECC90` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80aecc90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80AECCA0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80aecca0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AECCB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aeccb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AECF60` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aecf60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AECFF0` (`d_enemiesNP`), 308 bytes.
pub unsafe fn create_80aecff0() -> u32 {
    let result = call1(0x8016_28C0, 0x730);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_1E1Cu32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_1E1Cu32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8007_F7A0, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x694) as usize, platform::rel(0x80B6_1A48u32));
        write_u32(result.wrapping_add(0x698) as usize, platform::rel(0x80B6_1AB8u32));
        write_u32(result.wrapping_add(0x69C) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x6A0) as usize, platform::rel(0x80B6_1AE8u32));
        write_u32(result.wrapping_add(0x6A4) as usize, platform::rel(0x80B6_1B00u32));
        write_u32(result.wrapping_add(0x6A8) as usize, result);
        write_u32(result.wrapping_add(0x6AC) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x6B0), result.wrapping_add(0x69C), result.wrapping_add(0x6A0), 0x8037_7A04);
        write_u32(result.wrapping_add(0x698) as usize, platform::rel(0x80B6_1A88u32));
        write_u32(result.wrapping_add(0x6D4) as usize, platform::rel(0x80B6_1AB8u32));
        write_u32(result.wrapping_add(0x6D8) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x6DC) as usize, platform::rel(0x80B6_1AE8u32));
        write_u32(result.wrapping_add(0x6E0) as usize, platform::rel(0x80B6_1B00u32));
        write_u32(result.wrapping_add(0x6E4) as usize, result);
        write_u32(result.wrapping_add(0x6E8) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x6EC), result.wrapping_add(0x6D8), result.wrapping_add(0x6DC), 0x8037_7A04);
        write_u32(result.wrapping_add(0x6D4) as usize, platform::rel(0x80B6_1A88u32));
        write_u32(result.wrapping_add(0x710) as usize, result.wrapping_add(0x698));
        write_u32(result.wrapping_add(0x694) as usize, platform::rel(0x80B6_1A08u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_1778u32));
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AED130` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80aed130(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AED280` (`d_enemiesNP`), 136 bytes.
pub unsafe fn destroy_80aed280(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AED310` (`d_enemiesNP`), 140 bytes.
pub unsafe fn destroy_80aed310(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AED3A0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8015f9f0_80aed3a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x694) != 0 {
            if arg3.wrapping_add(0x694) != 0 {
                if arg3.wrapping_add(0x6D4) != 0 {
                    if arg3.wrapping_add(0x6D4) != 0 {
                        if arg3.wrapping_add(0x6EC) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x6EC), 0);
                        }
                    }
                }
                if arg3.wrapping_add(0x698) != 0 {
                    if arg3.wrapping_add(0x698) != 0 {
                        if arg3.wrapping_add(0x6B0) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x6B0), 0);
                        }
                    }
                }
            }
        }
        call2(0x8007_F810, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80AED470` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_800690c0_80aed470(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x80B6_176Cu32), platform::rel(0x80B6_175Cu32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B6_1770u32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, stack as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BD0, (this + 0x544) as u32);
    let result_6 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_6
}

/// Calls `0x80AEEA30`.
///
/// # Original (untabled)
/// - Address: `0x80AED520` (`d_enemiesNP`), 196 bytes.
pub unsafe fn call_80aeea30_80aed520(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80AE_EA30usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B3_11F0usize));
    let local_10 = read_f32(stack + 8);
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x14, ((field_4 & 0xF).wrapping_add(1)) ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_1200usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_1200usize) + 4)));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0x1C, (((field_4 >> 4) & 0xF).wrapping_add(1)) ^ 0x8000_0000);
    let global_3 = read_f32(platform::rel(0x80B3_11F4usize));
    write_u32(stack + 0x18, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x80B3_11FCusize));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    write_f32(this + 0x71C, global);
    let global_5 = read_f32(platform::rel(0x80B3_11F8usize));
    write_f32(this + 0x714, (f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32);
    write_f32(this + 0x720, (f64::from(global_4) * f64::from(fsubs(local_18, global_2))) as f32);
    write_f32(this + 0x718, (f64::from(global_5) * f64::from(fsubs(local_20, global_2))) as f32);
    write_f32(this + 0x724, (f64::from(global_4) * f64::from(fsubs(local_20, global_2))) as f32);
    write_f32(this + 0x728, local_10);
    write_f32(stack, (f64::from(global_4) * f64::from(fsubs(local_18, global_2))) as f32);
    write_f32(stack + 4, (f64::from(global_4) * f64::from(fsubs(local_20, global_2))) as f32);
    ((field_4 & 0xF).wrapping_add(1)) ^ 0x8000_0000
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AED5F0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_801c0bd0_80aed5f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_71c = read_f32(this + 0x71C);
    let field_718 = read_f32(this + 0x718);
    let field_714 = read_f32(this + 0x714);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call(stack as u32, field_714, field_718, field_71c);
    call3(0x801C_0540, (this + 0x7C) as u32, stack as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0x720) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AED690` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80aed690(this: usize) -> u32 {
    let object_694 = read_u32(this + 0x694) as usize;
    let method = read_u32(object_694 + 0x18) as usize;
    let result = call1(method, (this + 0x694) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AED6A0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_18_80aed6a0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Stores to `+0x654`.
///
/// # Original (untabled)
/// - Address: `0x80AED6C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_654_80aed6c0(this: usize) {
    let field_654 = read_u32(this + 0x654);
    write_u32(this + 0x654, field_654 | 4);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AED6D0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_c_80aed6d0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80AED6F0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_10_80aed6f0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AED710` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80aed710(this: usize) -> u32 {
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
/// - Address: `0x80AED780` (`d_enemiesNP`), 24 bytes.
pub unsafe fn get_7c_80aed780(this: usize) -> u32 {
    let field_7c = read_u32(this + 0x7C);
    ((((this + 0x40) as u32).wrapping_sub(field_7c)).leading_zeros()) >> 5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AED7A0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80aed7a0(this: usize) -> u32 {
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
/// - Address: `0x80AED800` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_28_80aed800(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80AED820` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_2c_80aed820(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AED840` (`d_enemiesNP`), 96 bytes.
pub unsafe fn call_slot_c_80aed840(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80AED8A0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80aed8a0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AED8B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_28_80aed8b0(this: usize) -> u32 {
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
/// - Address: `0x80AED8D0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80aed8d0(this: usize) -> u32 {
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
/// - Address: `0x80AED8F0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_30_80aed8f0(this: usize) -> u32 {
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
/// - Address: `0x80AED910` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_1c_80aed910(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x1C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AED930` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_18_80aed930(this: usize) -> u32 {
    write_u32(this + 0x7C, (this + 0x40) as u32);
    let object_40 = read_u32(this + 0x40) as usize;
    let method = read_u32(object_40 + 0x18) as usize;
    let result = call1(method, (this + 0x40) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80AED950` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_20_80aed950(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80AED970` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_slot_24_80aed970(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x24) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AED990` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80aed990(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x28) as usize;
    let result = call1(method, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AED9A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80aed9a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80AED9B0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_10_80aed9b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AED9C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80aed9c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AED9D0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80aed9d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80AED9E0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80aed9e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80AED9F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_20_80aed9f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80AEDA00` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_24_80aeda00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80AEDA10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80aeda10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80AEDA20` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80aeda20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AEDA30` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aeda30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AEDBE0` (`d_enemiesNP`), 176 bytes.
pub unsafe fn call_slot_18_80aedbe0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_1214usize));
    let global_2 = read_f32(platform::rel(0x80B3_1210usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x80B3_1218usize));
    let field_d4 = read_f32(this + 0xD4);
    let field_d0 = read_f32(this + 0xD0);
    write_f32(this + 0x3EC, field_ac);
    write_f32(this + 0x3F0, field_b0);
    write_f32(this + 0x3F4, field_b4);
    write_f32(this + 0xB8, field_ac);
    write_f32(this + 0xBC, field_b0);
    write_f32(this + 0xC0, field_b4);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global);
    write_f32(this + 0x320, field_d0);
    write_f32(this + 0x324, field_d4);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_u32(this + 0x3E0, 0);
    write_u32(this + 0x3DC, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x80B7_7690u32), platform::rel(0x80B3_1208u32), global, global_2, field_b4, field_b0, field_ac, field_d0, field_d4);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AEDCC0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aedcc0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AEDCD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aedcd0() -> u32 {
    1
}

/// Stores 8 fields, starting at `+0x3E8`.
///
/// # Original (untabled)
/// - Address: `0x80AEDCE0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn copy_into_3e8_80aedce0(this: usize, value1: f32) -> f32 {
    let field_3dc = read_u32(this + 0x3DC);
    if field_3dc == 1 {
        return value1;
    }
    let global = read_f32(platform::rel(0x80B3_1214usize));
    let global_2 = read_f32(platform::rel(0x80B3_121Cusize));
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x3E8, 0);
    write_u32(this + 0x3D0, 1);
    write_u32(this + 0x3D4, field_4 >> 24);
    write_u16(this + 0x3E6, 0);
    write_u16(this + 0x3E4, 0);
    write_f32(this + 0x3FC, global);
    write_f32(this + 0x400, global);
    write_f32(this + 0x3F8, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEDD30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aedd30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEE200` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aee200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEE210` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aee210() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80AEE220` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_slot_18_80aee220(this: usize) -> u32 {
    let field_3d8 = u32::from(read_u16(this + 0x3D8));
    if field_3d8 != 0 {
        write_u16(this + 0x3D8, field_3d8.wrapping_sub(1) as u16);
    }
    let field_3d8_2 = u32::from(read_u16(this + 0x3D8));
    if field_3d8_2 != 0 {
        return this as u32;
    }
    write_u32(this + 0x3DC, 1);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x80B7_7690u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AEE270` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80aee270(this: usize) {
    let global = read_f32(platform::rel(0x80B3_1214usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEE290` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aee290() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEE2A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aee2a0() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AEE2B0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_e8_80aee2b0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_1214usize));
    let global_2 = read_f32(platform::rel(0x80B3_1238usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEE2E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aee2e0() {
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80AEE2F0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_ec_80aee2f0(this: usize) -> f32 {
    let field_ec = read_f32(this + 0xEC);
    let field_114 = read_f32(this + 0x114);
    let field_f8 = read_f32(this + 0xF8);
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(field_114)));
    if fadds(f64::from(field_ec), f64::from(field_114)) < field_f8 {
        write_f32(this + 0xEC, field_f8);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_ec_2 = read_f32(this + 0xEC);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_ec_2)));
    field_b0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEE330` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80aee330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEE390` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80aee390() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_1C88usize));
    let global_2 = read_u32(platform::rel(0x80B6_1C8Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_1C90usize));
    let global_4 = read_u32(platform::rel(0x80B6_1C94usize));
    let global_5 = read_u32(platform::rel(0x80B6_1C98usize));
    let global_6 = read_u32(platform::rel(0x80B6_1C9Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_1CA0usize));
    let global_8 = read_u32(platform::rel(0x80B6_1CA4usize));
    let global_9 = read_u32(platform::rel(0x80B6_1CA8usize));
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
    method_call(platform::rel(0x80B7_7650u32), platform::rel(0x80B6_1D18u32), platform::rel(0x80B6_1CA0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_7650usize), platform::rel(0x80B6_1DBCu32));
    write_u32(platform::rel(0x80B7_765Cusize), local_8c);
    write_u32(platform::rel(0x80B7_7660usize), local_90);
    write_u32(platform::rel(0x80B7_7664usize), local_94);
    write_u32(platform::rel(0x80B7_7668usize), local_80);
    write_u32(platform::rel(0x80B7_766Cusize), local_84);
    write_u32(platform::rel(0x80B7_7670usize), local_88);
    write_u32(platform::rel(0x80B7_7674usize), local_74);
    write_u32(platform::rel(0x80B7_7678usize), local_78);
    write_u32(platform::rel(0x80B7_767Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7650u32), platform::rel(0x80AE_E6D0u32), platform::rel(0x80B7_7640u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B6_1CACusize));
    let global_11 = read_u32(platform::rel(0x80B6_1CB0usize));
    let global_12 = read_u32(platform::rel(0x80B6_1CB4usize));
    let global_13 = read_u32(platform::rel(0x80B6_1CB8usize));
    let global_14 = read_u32(platform::rel(0x80B6_1CBCusize));
    let global_15 = read_u32(platform::rel(0x80B6_1CC0usize));
    let global_16 = read_u32(platform::rel(0x80B6_1CC4usize));
    let global_17 = read_u32(platform::rel(0x80B6_1CC8usize));
    let global_18 = read_u32(platform::rel(0x80B6_1CCCusize));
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
    method_call(platform::rel(0x80B7_7690u32), platform::rel(0x80B6_1D44u32), platform::rel(0x80B6_1CC4u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7690usize), platform::rel(0x80B6_1DBCu32));
    write_u32(platform::rel(0x80B7_769Cusize), local_68);
    write_u32(platform::rel(0x80B7_76A0usize), local_6c);
    write_u32(platform::rel(0x80B7_76A4usize), local_70);
    write_u32(platform::rel(0x80B7_76A8usize), local_5c);
    write_u32(platform::rel(0x80B7_76ACusize), local_60);
    write_u32(platform::rel(0x80B7_76B0usize), local_64);
    write_u32(platform::rel(0x80B7_76B4usize), local_50);
    write_u32(platform::rel(0x80B7_76B8usize), local_54);
    write_u32(platform::rel(0x80B7_76BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7690u32), platform::rel(0x80AE_E6D0u32), platform::rel(0x80B7_7680u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B6_1CD0usize));
    let global_20 = read_u32(platform::rel(0x80B6_1CD4usize));
    let global_21 = read_u32(platform::rel(0x80B6_1CD8usize));
    let global_22 = read_u32(platform::rel(0x80B6_1CDCusize));
    let global_23 = read_u32(platform::rel(0x80B6_1CE0usize));
    let global_24 = read_u32(platform::rel(0x80B6_1CE4usize));
    let global_25 = read_u32(platform::rel(0x80B6_1CE8usize));
    let global_26 = read_u32(platform::rel(0x80B6_1CECusize));
    let global_27 = read_u32(platform::rel(0x80B6_1CF0usize));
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
    method_call(platform::rel(0x80B7_76D0u32), platform::rel(0x80B6_1D6Cu32), platform::rel(0x80B6_1CE8u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_76D0usize), platform::rel(0x80B6_1DBCu32));
    write_u32(platform::rel(0x80B7_76DCusize), local_44);
    write_u32(platform::rel(0x80B7_76E0usize), local_48);
    write_u32(platform::rel(0x80B7_76E4usize), local_4c);
    write_u32(platform::rel(0x80B7_76E8usize), local_38);
    write_u32(platform::rel(0x80B7_76ECusize), local_3c);
    write_u32(platform::rel(0x80B7_76F0usize), local_40);
    write_u32(platform::rel(0x80B7_76F4usize), local_2c);
    write_u32(platform::rel(0x80B7_76F8usize), local_30);
    write_u32(platform::rel(0x80B7_76FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_76D0u32), platform::rel(0x80AE_E6D0u32), platform::rel(0x80B7_76C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B6_1CF4usize));
    let global_29 = read_u32(platform::rel(0x80B6_1CF8usize));
    let global_30 = read_u32(platform::rel(0x80B6_1CFCusize));
    let global_31 = read_u32(platform::rel(0x80B6_1D00usize));
    let global_32 = read_u32(platform::rel(0x80B6_1D04usize));
    let global_33 = read_u32(platform::rel(0x80B6_1D08usize));
    let global_34 = read_u32(platform::rel(0x80B6_1D0Cusize));
    let global_35 = read_u32(platform::rel(0x80B6_1D10usize));
    let global_36 = read_u32(platform::rel(0x80B6_1D14usize));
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
    method_call(platform::rel(0x80B7_7710u32), platform::rel(0x80B6_1D98u32), platform::rel(0x80B6_1D0Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7710usize), platform::rel(0x80B6_1DBCu32));
    write_u32(platform::rel(0x80B7_771Cusize), local_20);
    write_u32(platform::rel(0x80B7_7720usize), local_24);
    write_u32(platform::rel(0x80B7_7724usize), local_28);
    write_u32(platform::rel(0x80B7_7728usize), local_14);
    write_u32(platform::rel(0x80B7_772Cusize), local_18);
    write_u32(platform::rel(0x80B7_7730usize), local_1c);
    write_u32(platform::rel(0x80B7_7734usize), global_28);
    write_u32(platform::rel(0x80B7_7738usize), local_c);
    write_u32(platform::rel(0x80B7_773Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_7710u32), platform::rel(0x80AE_E6D0u32), platform::rel(0x80B7_7700u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEE730` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aee730(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AEE7C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aee7c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEE980` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_800690c0_80aee980(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x80B6_1E10u32), platform::rel(0x80B6_1DFCu32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B6_1E10u32));
    write_u32(stack, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, stack as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call2(platform::rel(0x80AE_EFA0usize), this as u32, (this + 0x544) as u32);
    let result_6 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_6
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEEAB0` (`d_enemiesNP`), 424 bytes.
pub unsafe fn step_through_8007fb10_80aeeab0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x280) as usize;
    call1(method_2, this as u32);
    let field_38f = u32::from(read_u8(this + 0x38F));
    if field_38f == 0 {
        let global = read_f32(platform::rel(0x80B3_1258usize));
        write_f32(this + 0xB4, global);
    }
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xB8, field_ac);
    write_f32(this + 0xBC, field_b0);
    write_f32(this + 0xC0, field_b4);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0x284) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0, field_ac);
    let global_2 = read_f32(platform::rel(0x80B3_125Cusize));
    let field_e0 = read_f32(this + 0xE0);
    let global_3 = read_f32(platform::rel(0x80B3_1260usize));
    let field_dc = read_f32(this + 0xDC);
    let global_4 = read_f32(platform::rel(0x80B3_1258usize));
    write_f32(this + 0xD4, (f64::from(global_2) * f64::from(field_e0)) as f32);
    let global_5 = read_f32(platform::rel(0x80B3_1264usize));
    write_f32(this + 0xD0, (f64::from(global_3) * f64::from(field_dc)) as f32);
    let global_6 = read_f32(platform::rel(0x80B3_1268usize));
    write_f32(this + 0xD8, global_4);
    write_f32(stack + 0xC, global_4);
    write_f32(stack + 0x10, global_4);
    write_f32(stack + 0x14, global_5);
    write_f32(stack + 0x18, global_6);
    write_u32(stack + 0x1C, platform::rel(0x80AE_EDE0u32));
    write_u32(stack + 0x20, platform::rel(0x80AE_EE30u32));
    write_u32(stack + 0x24, platform::rel(0x80AE_EE80u32));
    write_f32(stack, field_dc);
    write_f32(stack + 4, field_e0);
    let field_e4 = read_f32(this + 0xE4);
    write_f32(stack + 8, field_e4);
    let field_38f_2 = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x584) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f_2, stack as u32, platform::rel(0x80AE_EE30u32), platform::rel(0x80AE_EDE0u32), global_5, global_4, field_dc, field_e0);
    write_u32(this + 0x5D0, platform::rel(0x80AE_EF10u32));
    write_u32(this + 0x5D4, platform::rel(0x80AE_EF30u32));
    write_u32(this + 0x5D8, platform::rel(0x80AE_EF50u32));
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_3 + 0x288) as usize;
    call4(method, this as u32, platform::rel(0x80AE_EF50u32), platform::rel(0x80AE_EF30u32), platform::rel(0x80AE_EF10u32));
    call1(0x8007_F900, (this + 0x584) as u32);
    let global_7 = read_f32(platform::rel(0x80B3_1258usize));
    let global_8 = read_f32(platform::rel(0x80B3_126Cusize));
    let field_d4 = read_f32(this + 0xD4);
    let field_d0 = read_f32(this + 0xD0);
    write_f32(this + 0xE8, global_7);
    write_f32(this + 0xEC, global_7);
    write_f32(this + 0xF0, global_7);
    write_f32(this + 0x114, global_7);
    write_f32(this + 0x320, field_d0);
    write_f32(this + 0x324, field_d4);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_8);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_4 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_7750u32), global_7, field_d0, field_d4);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEEC60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aeec60() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEEC70` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_8007fda0_80aeec70(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_694 = read_u32(this + 0x694) as usize;
    let method = read_u32(object_694 + 0x10) as usize;
    call1(method, (this + 0x694) as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_c0 = read_f32(this + 0xC0);
    let field_b0 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    let field_ac = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    write_f32(stack + 8, fsubs(f64::from(field_b4), f64::from(field_c0)));
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(field_bc)));
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(field_b8)));
    write_f32(this + 0x67C, fsubs(f64::from(field_ac), f64::from(field_b8)));
    write_f32(this + 0x680, fsubs(f64::from(field_b0), f64::from(field_bc)));
    write_f32(this + 0x684, fsubs(f64::from(field_b4), f64::from(field_c0)));
    let method_call = platform::guest_fn!(0x8007_FDA0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x584) as u32, field_ac, fsubs(f64::from(field_b0), f64::from(field_bc)), fsubs(f64::from(field_b4), f64::from(field_c0)));
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEED00` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_801c0bd0_80aeed00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_d8 = read_f32(this + 0xD8);
    let field_b0 = read_f32(this + 0xB0);
    let field_d4 = read_f32(this + 0xD4);
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_b0), f64::from(field_d4)), fadds(f64::from(field_b4), f64::from(field_d8)), field_b0);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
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
/// - Address: `0x80AEEDB0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80aeedb0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x584));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEEDE0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80056370_80aeede0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_c8 = read_f32(this + 0xC8);
    let global = read_f32(platform::rel(0x80B3_1258usize));
    if field_c8 > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_c8);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_c8);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEEE30` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80056370_80aeee30(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    let field_c8 = read_f32(this + 0xC8);
    let global = read_f32(platform::rel(0x80B3_1258usize));
    if field_c8 < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_c8);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_c8);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEEE80` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80056370_80aeee80(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_c4 = read_f32(this + 0xC4);
        let global = read_f32(platform::rel(0x80B3_1258usize));
        if field_c4 > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_c4);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_c4);
        return result_2;
    }
    let field_c4_2 = read_f32(this + 0xC4);
    let global_2 = read_f32(platform::rel(0x80B3_1258usize));
    if field_c4_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_c4_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_c4_2);
    result_4
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80AEEF10` (`d_enemiesNP`), 28 bytes.
pub unsafe fn query_0_80aeef10(this: usize) -> u32 {
    let field_c8 = read_f32(this + 0xC8);
    let global = read_f32(platform::rel(0x80B3_1258usize));
    u32::from(field_c8 > global)
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80AEEF30` (`d_enemiesNP`), 28 bytes.
pub unsafe fn query_0_80aeef30(this: usize) -> u32 {
    let field_c8 = read_f32(this + 0xC8);
    let global = read_f32(platform::rel(0x80B3_1258usize));
    u32::from(field_c8 < global)
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80AEEF50` (`d_enemiesNP`), 72 bytes.
pub unsafe fn test_state_80aeef50(this: usize, _arg4: u32, arg5: u32) -> u32 {
    if arg5 != 0 {
        let field_c4 = read_f32(this + 0xC4);
        let global = read_f32(platform::rel(0x80B3_1258usize));
        if !(field_c4 > global) {
            return 0;
        }
        return 1;
    }
    let field_c4_2 = read_f32(this + 0xC4);
    let global_2 = read_f32(platform::rel(0x80B3_1258usize));
    if field_c4_2 < global_2 {
        return 1;
    }
    0
}

/// Stores 9 fields, starting at `+0x668`.
///
/// # Original (untabled)
/// - Address: `0x80AEF0D0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn copy_into_668_80aef0d0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_1258usize));
    let global_2 = read_f32(platform::rel(0x80B3_1270usize));
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x668, 0xFFFF_FFFF);
    write_u32(this + 0x66C, 1);
    write_u32(this + 0x670, field_4 >> 24);
    write_u16(this + 0x678, 0);
    write_u16(this + 0x676, 0);
    write_u16(this + 0x674, 0);
    write_f32(this + 0x68C, global);
    write_f32(this + 0x690, global);
    write_f32(this + 0x688, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEF120` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aef120() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AEF5D0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80aef5d0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_1258usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEF5F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aef5f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEF600` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aef600() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AEF610` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_e8_80aef610(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_1258usize));
    let global_2 = read_f32(platform::rel(0x80B3_1290usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AEF640` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aef640() {
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80AEF650` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_ec_80aef650(this: usize) -> f32 {
    let field_ec = read_f32(this + 0xEC);
    let field_114 = read_f32(this + 0x114);
    let field_f8 = read_f32(this + 0xF8);
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(field_114)));
    if fadds(f64::from(field_ec), f64::from(field_114)) < field_f8 {
        write_f32(this + 0xEC, field_f8);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_ec_2 = read_f32(this + 0xEC);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_ec_2)));
    field_b0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEF690` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80aef690() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_2238usize));
    let global_2 = read_u32(platform::rel(0x80B6_223Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_2240usize));
    let global_4 = read_u32(platform::rel(0x80B6_2244usize));
    let global_5 = read_u32(platform::rel(0x80B6_2248usize));
    let global_6 = read_u32(platform::rel(0x80B6_224Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_2250usize));
    let global_8 = read_u32(platform::rel(0x80B6_2254usize));
    let global_9 = read_u32(platform::rel(0x80B6_2258usize));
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
    method_call(platform::rel(0x80B7_7750u32), platform::rel(0x80B6_22A4u32), platform::rel(0x80B6_2250u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7750usize), platform::rel(0x80B6_230Cu32));
    write_u32(platform::rel(0x80B7_775Cusize), local_68);
    write_u32(platform::rel(0x80B7_7760usize), local_6c);
    write_u32(platform::rel(0x80B7_7764usize), local_70);
    write_u32(platform::rel(0x80B7_7768usize), local_5c);
    write_u32(platform::rel(0x80B7_776Cusize), local_60);
    write_u32(platform::rel(0x80B7_7770usize), local_64);
    write_u32(platform::rel(0x80B7_7774usize), local_50);
    write_u32(platform::rel(0x80B7_7778usize), local_54);
    write_u32(platform::rel(0x80B7_777Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7750u32), platform::rel(0x80AE_F910u32), platform::rel(0x80B7_7740u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B6_225Cusize));
    let global_11 = read_u32(platform::rel(0x80B6_2260usize));
    let global_12 = read_u32(platform::rel(0x80B6_2264usize));
    let global_13 = read_u32(platform::rel(0x80B6_2268usize));
    let global_14 = read_u32(platform::rel(0x80B6_226Cusize));
    let global_15 = read_u32(platform::rel(0x80B6_2270usize));
    let global_16 = read_u32(platform::rel(0x80B6_2274usize));
    let global_17 = read_u32(platform::rel(0x80B6_2278usize));
    let global_18 = read_u32(platform::rel(0x80B6_227Cusize));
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
    method_call(platform::rel(0x80B7_7790u32), platform::rel(0x80B6_22C8u32), platform::rel(0x80B6_2274u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7790usize), platform::rel(0x80B6_230Cu32));
    write_u32(platform::rel(0x80B7_779Cusize), local_44);
    write_u32(platform::rel(0x80B7_77A0usize), local_48);
    write_u32(platform::rel(0x80B7_77A4usize), local_4c);
    write_u32(platform::rel(0x80B7_77A8usize), local_38);
    write_u32(platform::rel(0x80B7_77ACusize), local_3c);
    write_u32(platform::rel(0x80B7_77B0usize), local_40);
    write_u32(platform::rel(0x80B7_77B4usize), local_2c);
    write_u32(platform::rel(0x80B7_77B8usize), local_30);
    write_u32(platform::rel(0x80B7_77BCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7790u32), platform::rel(0x80AE_F910u32), platform::rel(0x80B7_7780u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B6_2280usize));
    let global_20 = read_u32(platform::rel(0x80B6_2284usize));
    let global_21 = read_u32(platform::rel(0x80B6_2288usize));
    let global_22 = read_u32(platform::rel(0x80B6_228Cusize));
    let global_23 = read_u32(platform::rel(0x80B6_2290usize));
    let global_24 = read_u32(platform::rel(0x80B6_2294usize));
    let global_25 = read_u32(platform::rel(0x80B6_2298usize));
    let global_26 = read_u32(platform::rel(0x80B6_229Cusize));
    let global_27 = read_u32(platform::rel(0x80B6_22A0usize));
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
    method_call(platform::rel(0x80B7_77D0u32), platform::rel(0x80B6_22ECu32), platform::rel(0x80B6_2298u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_77D0usize), platform::rel(0x80B6_230Cu32));
    write_u32(platform::rel(0x80B7_77DCusize), local_20);
    write_u32(platform::rel(0x80B7_77E0usize), local_24);
    write_u32(platform::rel(0x80B7_77E4usize), local_28);
    write_u32(platform::rel(0x80B7_77E8usize), local_14);
    write_u32(platform::rel(0x80B7_77ECusize), local_18);
    write_u32(platform::rel(0x80B7_77F0usize), local_1c);
    write_u32(platform::rel(0x80B7_77F4usize), global_19);
    write_u32(platform::rel(0x80B7_77F8usize), local_c);
    write_u32(platform::rel(0x80B7_77FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_77D0u32), platform::rel(0x80AE_F910u32), platform::rel(0x80B7_77C0u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEF970` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aef970(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AEFA00` (`d_enemiesNP`), 376 bytes.
pub unsafe fn create_80aefa00() -> u32 {
    let result = call1(0x8016_28C0, 0x800);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_23A8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_23A8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5CC));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x5EC));
        write_u32(result.wrapping_add(0x62C) as usize, 0);
        write_u32(result.wrapping_add(0x630) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x634) as usize, 0);
        write_u32(result.wrapping_add(0x638) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x63C));
        write_u32(result.wrapping_add(0x630) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x658) as usize, 0);
        write_u32(result.wrapping_add(0x65C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x660) as usize, 0);
        write_u32(result.wrapping_add(0x664) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x668));
        write_u32(result.wrapping_add(0x65C) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x684) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x688), platform::rel(0x80A2_FC30u32), platform::rel(0x80A0_0240u32), 8, 4);
        call5(0x802D_C9A0, result.wrapping_add(0x6A8), platform::rel(0x80A2_FC30u32), platform::rel(0x80A0_0240u32), 8, 4);
        call1(0x802D_7AA0, result.wrapping_add(0x6D8));
        write_u32(result.wrapping_add(0x6D8) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x7EC) as usize, 0);
        write_u32(result.wrapping_add(0x7F0) as usize, 0);
        write_u8(result.wrapping_add(0x7F4) as usize, 0);
        write_u8(result.wrapping_add(0x7F5) as usize, 0);
        write_u32(result.wrapping_add(0x7F8) as usize, 0);
        write_u32(result.wrapping_add(0x7FC) as usize, 0);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AEFF50` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_80064f50_80aeff50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_630 = read_u32(this + 0x630) as usize;
    let method_3 = read_u32(object_630 + 0x14) as usize;
    call1(method_3, (this + 0x630) as u32);
    let object_65c = read_u32(this + 0x65C) as usize;
    let method_2 = read_u32(object_65c + 0x14) as usize;
    call1(method_2, (this + 0x65C) as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394_2 + 0x28) as usize;
    let result_4 = call1(method_4, (this + 0x394) as u32);
    let vtable = read_u32(result_4 as usize) as usize;
    let method_5 = read_u32(vtable + 0x14) as usize;
    let result_5 = call2(method_5, result_4, platform::rel(0x80B7_7810u32));
    if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    call1(platform::rel(0x80AF_0010usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF01C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af01c0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF01D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af01d0() -> u32 {
    1
}

/// Stores 3 fields, starting at `+0x390`.
///
/// # Original (untabled)
/// - Address: `0x80AF0610` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_390_80af0610(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(((field_348 ^ 1).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u8(this + 0x390, 1);
    write_u16(this + 0x500, 9);
    write_u16(this + 0x6D4, ((field_7fbd3e60 as i8 as u32).wrapping_mul(0xD00)) as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF0650` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af0650() {
}

/// Stores 3 fields, starting at `+0xDC`.
///
/// # Original (untabled)
/// - Address: `0x80AF0760` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_dc_80af0760(this: usize) {
    let global = read_f32(platform::rel(0x80B3_12A0usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF0780` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af0780() {
}

/// Calls `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80AF0790` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_80064d10_80af0790(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_35c & field_4) | (field_358 & field_0) != 0 {
        return this as u32;
    }
    let result = call4(0x8006_4D10, this as u32, 1, field_358, field_35c);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF07D0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_8016d4b0_80af07d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x6D8) as u32) != 0 {
            write_u32(this + 0x6D8, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x6D8) as u32, 0x8032_9958);
            if ((this + 0x6D8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x6D8) as u32, 0);
            }
        }
        call4(0x802D_CA98, (this + 0x6A8) as u32, platform::rel(0x80A0_0240u32), 8, 4);
        call4(0x802D_CA98, (this + 0x688) as u32, platform::rel(0x80A0_0240u32), 8, 4);
        call2(0x8016_5E70, (this + 0x65C) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x630) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x5EC) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x5C0) as u32, 0xFFFF_FFFF);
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF08F0` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80af08f0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_2640usize));
    let global_2 = read_u32(platform::rel(0x80B6_2644usize));
    let global_3 = read_u32(platform::rel(0x80B6_2648usize));
    let global_4 = read_u32(platform::rel(0x80B6_264Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_2650usize));
    let global_6 = read_u32(platform::rel(0x80B6_2654usize));
    let global_7 = read_u32(platform::rel(0x80B6_2658usize));
    let global_8 = read_u32(platform::rel(0x80B6_265Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_2660usize));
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
    method_call(platform::rel(0x80B7_7810u32), platform::rel(0x80B6_26ACu32), platform::rel(0x80B6_2658u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7810usize), platform::rel(0x80B6_2704u32));
    write_u32(platform::rel(0x80B7_781Cusize), local_68);
    write_u32(platform::rel(0x80B7_7820usize), local_6c);
    write_u32(platform::rel(0x80B7_7824usize), local_70);
    write_u32(platform::rel(0x80B7_7828usize), local_5c);
    write_u32(platform::rel(0x80B7_782Cusize), local_60);
    write_u32(platform::rel(0x80B7_7830usize), local_64);
    write_u32(platform::rel(0x80B7_7834usize), local_50);
    write_u32(platform::rel(0x80B7_7838usize), local_54);
    write_u32(platform::rel(0x80B7_783Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7810u32), platform::rel(0x80AF_0B70u32), platform::rel(0x80B7_7800u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B6_2664usize));
    let global_11 = read_u32(platform::rel(0x80B6_2668usize));
    let global_12 = read_u32(platform::rel(0x80B6_266Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_2670usize));
    let global_14 = read_u32(platform::rel(0x80B6_2674usize));
    let global_15 = read_u32(platform::rel(0x80B6_2678usize));
    let global_16 = read_u32(platform::rel(0x80B6_267Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_2680usize));
    let global_18 = read_u32(platform::rel(0x80B6_2684usize));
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
    method_call(platform::rel(0x80B7_7850u32), platform::rel(0x80B6_26C8u32), platform::rel(0x80B6_267Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7850usize), platform::rel(0x80B6_2704u32));
    write_u32(platform::rel(0x80B7_785Cusize), local_44);
    write_u32(platform::rel(0x80B7_7860usize), local_48);
    write_u32(platform::rel(0x80B7_7864usize), local_4c);
    write_u32(platform::rel(0x80B7_7868usize), local_38);
    write_u32(platform::rel(0x80B7_786Cusize), local_3c);
    write_u32(platform::rel(0x80B7_7870usize), local_40);
    write_u32(platform::rel(0x80B7_7874usize), local_2c);
    write_u32(platform::rel(0x80B7_7878usize), local_30);
    write_u32(platform::rel(0x80B7_787Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7850u32), platform::rel(0x80AF_0B70u32), platform::rel(0x80B7_7840u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B6_2688usize));
    let global_20 = read_u32(platform::rel(0x80B6_268Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_2690usize));
    let global_22 = read_u32(platform::rel(0x80B6_2694usize));
    let global_23 = read_u32(platform::rel(0x80B6_2698usize));
    let global_24 = read_u32(platform::rel(0x80B6_269Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_26A0usize));
    let global_26 = read_u32(platform::rel(0x80B6_26A4usize));
    let global_27 = read_u32(platform::rel(0x80B6_26A8usize));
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
    method_call(platform::rel(0x80B7_7890u32), platform::rel(0x80B6_26E8u32), platform::rel(0x80B6_26A0u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7890usize), platform::rel(0x80B6_2704u32));
    write_u32(platform::rel(0x80B7_789Cusize), local_20);
    write_u32(platform::rel(0x80B7_78A0usize), local_24);
    write_u32(platform::rel(0x80B7_78A4usize), local_28);
    write_u32(platform::rel(0x80B7_78A8usize), local_14);
    write_u32(platform::rel(0x80B7_78ACusize), local_18);
    write_u32(platform::rel(0x80B7_78B0usize), local_1c);
    write_u32(platform::rel(0x80B7_78B4usize), global_19);
    write_u32(platform::rel(0x80B7_78B8usize), local_c);
    write_u32(platform::rel(0x80B7_78BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_7890u32), platform::rel(0x80AF_0B70u32), platform::rel(0x80B7_7880u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF0BD0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80af0bd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AF0C60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af0c60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF0D60` (`d_enemiesNP`), 400 bytes.
pub unsafe fn step_through_80af1500_80af0d60(this: usize) -> u32 {
    let global = u32::from(read_u8(0x8042_9D28));
    if global != 0 {
        let global_2 = read_f32(platform::rel(0x80B3_12E8usize));
        write_f32(this + 0xB4, global_2);
    } else {
        let field_4 = read_u32(this + 4);
        if (field_4 >> 8) & 0xF != 0 {
            let global_3 = read_f32(platform::rel(0x80B3_12ECusize));
            write_f32(this + 0xB4, global_3);
        } else {
            let global_4 = read_f32(platform::rel(0x80B3_12F0usize));
            write_f32(this + 0xB4, global_4);
        }
    }
    call1(platform::rel(0x80AF_1500usize), this as u32);
    let field_4_2 = read_u32(this + 4);
    write_u32(this + 0x668, field_4_2 & 0xF);
    call6(0x8007_FB10, (this + 0x584) as u32, this as u32, platform::rel(0x80B6_2744u32), 1, 0, 0);
    write_u32(this + 0x650, 6);
    call1(0x8007_F900, (this + 0x584) as u32);
    let global_5 = read_f32(platform::rel(0x80B3_12F4usize));
    let global_6 = read_f32(platform::rel(0x80B3_12F8usize));
    let global_7 = read_f32(platform::rel(0x80B3_12FCusize));
    let global_8 = read_f32(platform::rel(0x80B3_12CCusize));
    let global_9 = read_f32(platform::rel(0x80B3_12C8usize));
    let global_10 = read_f32(platform::rel(0x80B3_12D4usize));
    let global_11 = read_f32(platform::rel(0x80B3_12D0usize));
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    write_f32(this + 0xD0, global_6);
    write_f32(this + 0xD4, global_7);
    write_f32(this + 0xD8, global_6);
    write_u8(this + 0x36D, 2);
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_11);
    write_f32(this + 0x31C, global_10);
    let pointer = read_u32(0x8042_A078) as usize;
    let global_12 = read_u32(0x8042_9D20);
    let field_0 = read_u32(pointer);
    let field_4_3 = read_u32(pointer + 4);
    let global_13 = read_u32(0x8042_9D24);
    if (field_4_3 & global_13) | (field_0 & global_12) == 0 {
        write_u16(this + 0x674, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_78D0u32), field_4_3, platform::rel(0x80B3_12C8u32), global_6, global_5, global_10, global_11, global_8, global_9);
    } else {
        write_u16(this + 0x674, 1);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_7910u32), field_4_3, platform::rel(0x80B3_12C8u32), global_6, global_5, global_10, global_11, global_8, global_9);
    }
    write_u8(this + 0x678, 0xFF);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80AF10B0` (`d_enemiesNP`), 228 bytes.
pub unsafe fn forward_to_8007f950_80af10b0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x584));
    1
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x80AF10E0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn call_slot_6c_80af10e0(this: usize, arg4: usize) -> u32 {
    let field_65c = read_u32(this + 0x65C);
    let chosen: u32;
    if field_65c & 1 != 0 {
        let field_674 = u32::from(read_u16(this + 0x674));
        let chosen_2: u32;
        if field_674 != 0 {
            let object_60 = read_u32(arg4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call1(method, arg4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            write_u8(this + 0x678, field_0 as u8);
            let field_38c = u32::from(read_u8(arg4 + 0x38C));
            if field_38c != 2 {
                write_u32(this + 0x6A0, 0);
            } else {
                write_u32(this + 0x6A0, 1);
            }
            chosen_2 = result;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80AF10E0`.
///
/// # Original (untabled)
/// - Address: `0x80AF1170` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80af10e0_80af1170(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AF_10E0usize), arg3);
    result
}

/// Calls `0x80AF10E0`.
///
/// # Original (untabled)
/// - Address: `0x80AF1180` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80af10e0_80af1180(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AF_10E0usize), arg3);
    result
}

/// Calls `0x80AF10E0`.
///
/// # Original (untabled)
/// - Address: `0x80AF1190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80af10e0_80af1190(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AF_10E0usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF11A0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80af1200_80af11a0(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, arg4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    write_u8(this + 0x678, field_0 as u8);
    let result_2 = call1(platform::rel(0x80AF_1200usize), this as u32);
    if result_2 == 0 {
        call1(0x8016_2510, this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF17E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af17e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF17F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af17f0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AF1800` (`d_enemiesNP`), 136 bytes.
pub unsafe fn call_slot_d4_80af1800(this: usize) -> u32 {
    let field_69c = u32::from(read_u8(this + 0x69C));
    if field_69c != 0 {
        write_u8(this + 0x69C, field_69c.wrapping_sub(1) as u8);
    }
    let field_69c_2 = u32::from(read_u8(this + 0x69C));
    if field_69c_2 == 1 {
        let field_668 = read_u32(this + 0x668);
        let global = read_u32(0x8042_9F10);
        write_u32(((global.wrapping_add(field_668 << 2)).wrapping_add(0x114)) as usize, 0);
    }
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    write_u16(this + 0x674, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call4(method, this as u32, platform::rel(0x80B7_7910u32), field_0, field_4);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF1890` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af1890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF18A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af18a0() {
}

/// Stores 11 fields, starting at `+0x670`.
///
/// # Original (untabled)
/// - Address: `0x80AF1940` (`d_enemiesNP`), 92 bytes.
pub unsafe fn copy_into_670_80af1940(this: usize) -> f32 {
    write_u16(this + 0x670, 0);
    let global = read_f32(platform::rel(0x80B3_133Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_1340usize));
    let global_3 = read_f32(platform::rel(0x80B3_1344usize));
    let global_4 = read_f32(platform::rel(0x80B3_12DCusize));
    let global_5 = read_f32(platform::rel(0x80B3_12D8usize));
    let global_6 = read_f32(platform::rel(0x80B3_12E4usize));
    let global_7 = read_f32(platform::rel(0x80B3_12E0usize));
    write_u16(this + 0x672, 0);
    write_u8(this + 0x69D, 0);
    write_u8(this + 0x69E, 0);
    write_f32(this + 0xF8, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_6);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF19A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af19a0() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80AF1B50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_80af1b50(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF1B60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af1b60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF1B70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af1b70() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF1B80` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80af1b80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80AF1FD0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80af1fd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AF2060` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af2060(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AF2250` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80af2250(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF26B0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_80af2810_80af26b0(this: usize) -> u32 {
    call1(platform::rel(0x80AF_2810usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_139Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_13A0usize));
    let global_3 = read_f32(platform::rel(0x80B3_13ACusize));
    let global_4 = read_f32(platform::rel(0x80B3_13B0usize));
    let global_5 = read_f32(platform::rel(0x80B3_13B4usize));
    let global_6 = read_f32(0x8042_BB08);
    let global_7 = read_f32(0x8042_BB0C);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_5);
    write_f32(this + 0x328, global_6);
    write_f32(this + 0x32C, global_7);
    let method_call = platform::guest_fn!(0x8016_A000, fn(u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x88C) as u32, global_6, global_5, global_4, global_3, global_2, global);
    let global_8 = read_f32(platform::rel(0x80B3_13A0usize));
    let global_9 = read_f32(platform::rel(0x80B3_13B8usize));
    write_f32(this + 0xD0, global_8);
    let global_10 = read_f32(platform::rel(0x80B3_13BCusize));
    write_f32(this + 0xD4, global_9);
    let global_11 = read_f32(platform::rel(0x80B3_13B4usize));
    write_f32(this + 0xD8, global_8);
    let global_12 = read_f32(platform::rel(0x80B3_13C0usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5B0) as u32, this as u32, platform::rel(0x80AF_3950u32), 0, 0, 1, 0, 0, global_10, global_11, global_9, global_12);
    call2(0x8007_FD80, (this + 0x5B0) as u32, (this + 0x7A8) as u32);
    call1(0x8007_F900, (this + 0x5B0) as u32);
    let global_13 = read_f32(platform::rel(0x80B3_13B8usize));
    let global_14 = read_f32(platform::rel(0x80B3_13BCusize));
    let global_15 = read_f32(platform::rel(0x80B3_13A0usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x694) as u32, this as u32, 0, 0, 0, 1, 0, 0, global_14, global_13, global_13, global_15);
    call1(0x8007_F900, (this + 0x694) as u32);
    write_u32(this + 0xB54, 0xFFFF_FFFF);
    write_u32(this + 0xB58, 0xFFFF_FFFF);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_79F0u32));
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF29B0` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_8007fda0_80af29b0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_7a4 = read_u16(this + 0x7A4) as i16 as u32;
    write_u16(this + 0x7A8, 0u32.wrapping_sub(field_7a4) as u16);
    call1(0x8007_FDA0, (this + 0x5B0) as u32);
    call1(0x8007_FDA0, (this + 0x694) as u32);
    call1(platform::rel(0x80AF_2CF0usize), this as u32);
    call1(platform::rel(0x80AF_2F60usize), this as u32);
    call2(platform::rel(0x80AF_3570usize), (stack + 0x28) as u32, this as u32);
    call2(platform::rel(0x80AF_3570usize), (stack + 0x1C) as u32, this as u32);
    call2(platform::rel(0x80AF_3570usize), (stack + 0x10) as u32, this as u32);
    let field_7a4_2 = read_u16(this + 0x7A4) as i16 as u32;
    let local_20 = read_f32(stack + 0x18);
    let local_28 = read_f32(stack + 0x20);
    let local_30 = read_f32(stack + 0x28);
    write_f32(this + 0x868, local_30);
    write_f32(this + 0x86C, local_28);
    write_f32(this + 0x870, local_20);
    write_u16(this + 0x874, 0);
    write_u16(this + 0x876, 0);
    write_u16(this + 0x878, 0u32.wrapping_sub(field_7a4_2) as u16);
    write_u16(stack + 0xC, 0u32.wrapping_sub(field_7a4_2) as u16);
    write_u16(stack + 4, 0u32.wrapping_sub(field_7a4_2) as u16);
    write_u16(stack + 8, 0);
    write_u16(stack + 0xA, 0);
    write_u16(stack, 0);
    write_u16(stack + 2, 0);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF2A90` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_80064af0_80af2a90(this: usize) -> u32 {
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
    call1(platform::rel(0x80AF_3640usize), this as u32);
    let field_888 = u32::from(read_u8(this + 0x888));
    if field_888 != 0 {
        call1(platform::rel(0x80AF_25A0usize), (this + 0x7BC) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF2BA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af2ba0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF2BB0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn step_through_8007f950_80af2bb0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x5B0));
    call1(0x8007_F950, arg3.wrapping_add(0x694));
    1
}

/// Writes fixed values, starting at `+0x778`.
///
/// # Original (untabled)
/// - Address: `0x80AF3A50` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_778_80af3a50(this: usize) {
    write_u32(this + 0x778, 0xFFFF_FFFF);
    write_u32(this + 0x77C, 0xFFFF_FFFF);
    write_u32(this + 0x780, 0xFFFF_FFFF);
    write_u32(this + 0x784, 0xFFFF_FFFF);
    write_u16(this + 0x7A4, 0);
    write_u16(this + 0x7A6, 0);
    write_u32(this + 0x7B4, 0);
    write_u32(this + 0x360, 1);
}

/// Writes fixed values, starting at `+0x7B4`.
///
/// # Original (untabled)
/// - Address: `0x80AF3A80` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_7b4_80af3a80(this: usize) {
    write_u32(this + 0x7B4, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF3BF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af3bf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF3D50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af3d50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF4140` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af4140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF42B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af42b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF43B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af43b0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF4630` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_802dca98_80af4630(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x8FC), platform::rel(0x80A0_5DF0u32), 0x128, 2);
        if arg3.wrapping_add(0x8C4) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x8C4), 0);
        }
        call2(0x8016_6A70, arg3.wrapping_add(0x898), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x7BC) != 0 {
            call2(0x8016_6A70, arg3.wrapping_add(0x83C), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x800) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x800), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x7C0), 0xFFFF_FFFF);
        }
        call2(0x8007_F810, arg3.wrapping_add(0x694), 0xFFFF_FFFF);
        call2(0x8007_F810, arg3.wrapping_add(0x5B0), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80AF4740` (`d_enemiesNP`), 1200 bytes.
pub unsafe fn step_through_8015f7c0_80af4740() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_2F80usize));
    let global_2 = read_u32(platform::rel(0x80B6_2F84usize));
    let global_3 = read_u32(platform::rel(0x80B6_2F88usize));
    let global_4 = read_u32(platform::rel(0x80B6_2F8Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_2F90usize));
    let global_6 = read_u32(platform::rel(0x80B6_2F94usize));
    let global_7 = read_u32(platform::rel(0x80B6_2F98usize));
    let global_8 = read_u32(platform::rel(0x80B6_2F9Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_2FA0usize));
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
    method_call(platform::rel(0x80B7_79F0u32), platform::rel(0x80B6_3058u32), platform::rel(0x80B6_2F98u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_79F0usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_79FCusize), local_d4);
    write_u32(platform::rel(0x80B7_7A00usize), local_d8);
    write_u32(platform::rel(0x80B7_7A04usize), local_dc);
    write_u32(platform::rel(0x80B7_7A08usize), local_c8);
    write_u32(platform::rel(0x80B7_7A0Cusize), local_cc);
    write_u32(platform::rel(0x80B7_7A10usize), local_d0);
    write_u32(platform::rel(0x80B7_7A14usize), local_bc);
    write_u32(platform::rel(0x80B7_7A18usize), local_c0);
    write_u32(platform::rel(0x80B7_7A1Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_79F0u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_79E0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B6_2FA4usize));
    let global_11 = read_u32(platform::rel(0x80B6_2FA8usize));
    let global_12 = read_u32(platform::rel(0x80B6_2FACusize));
    let global_13 = read_u32(platform::rel(0x80B6_2FB0usize));
    let global_14 = read_u32(platform::rel(0x80B6_2FB4usize));
    let global_15 = read_u32(platform::rel(0x80B6_2FB8usize));
    let global_16 = read_u32(platform::rel(0x80B6_2FBCusize));
    let global_17 = read_u32(platform::rel(0x80B6_2FC0usize));
    let global_18 = read_u32(platform::rel(0x80B6_2FC4usize));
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
    method_call(platform::rel(0x80B7_7A30u32), platform::rel(0x80B6_307Cu32), platform::rel(0x80B6_2FBCu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_7A30usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_7A3Cusize), local_b0);
    write_u32(platform::rel(0x80B7_7A40usize), local_b4);
    write_u32(platform::rel(0x80B7_7A44usize), local_b8);
    write_u32(platform::rel(0x80B7_7A48usize), local_a4);
    write_u32(platform::rel(0x80B7_7A4Cusize), local_a8);
    write_u32(platform::rel(0x80B7_7A50usize), local_ac);
    write_u32(platform::rel(0x80B7_7A54usize), local_98);
    write_u32(platform::rel(0x80B7_7A58usize), local_9c);
    write_u32(platform::rel(0x80B7_7A5Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7A30u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_7A20u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B6_2FC8usize));
    let global_20 = read_u32(platform::rel(0x80B6_2FCCusize));
    let global_21 = read_u32(platform::rel(0x80B6_2FD0usize));
    let global_22 = read_u32(platform::rel(0x80B6_2FD4usize));
    let global_23 = read_u32(platform::rel(0x80B6_2FD8usize));
    let global_24 = read_u32(platform::rel(0x80B6_2FDCusize));
    let global_25 = read_u32(platform::rel(0x80B6_2FE0usize));
    let global_26 = read_u32(platform::rel(0x80B6_2FE4usize));
    let global_27 = read_u32(platform::rel(0x80B6_2FE8usize));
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
    method_call(platform::rel(0x80B7_7A70u32), platform::rel(0x80B6_30A0u32), platform::rel(0x80B6_2FE0u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_7A70usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_7A7Cusize), local_8c);
    write_u32(platform::rel(0x80B7_7A80usize), local_90);
    write_u32(platform::rel(0x80B7_7A84usize), local_94);
    write_u32(platform::rel(0x80B7_7A88usize), local_80);
    write_u32(platform::rel(0x80B7_7A8Cusize), local_84);
    write_u32(platform::rel(0x80B7_7A90usize), local_88);
    write_u32(platform::rel(0x80B7_7A94usize), local_74);
    write_u32(platform::rel(0x80B7_7A98usize), local_78);
    write_u32(platform::rel(0x80B7_7A9Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7A70u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_7A60u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B6_2FECusize));
    let global_29 = read_u32(platform::rel(0x80B6_2FF0usize));
    let global_30 = read_u32(platform::rel(0x80B6_2FF4usize));
    let global_31 = read_u32(platform::rel(0x80B6_2FF8usize));
    let global_32 = read_u32(platform::rel(0x80B6_2FFCusize));
    let global_33 = read_u32(platform::rel(0x80B6_3000usize));
    let global_34 = read_u32(platform::rel(0x80B6_3004usize));
    let global_35 = read_u32(platform::rel(0x80B6_3008usize));
    let global_36 = read_u32(platform::rel(0x80B6_300Cusize));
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
    method_call(platform::rel(0x80B7_7AB0u32), platform::rel(0x80B6_30C8u32), platform::rel(0x80B6_3004u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7AB0usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_7ABCusize), local_68);
    write_u32(platform::rel(0x80B7_7AC0usize), local_6c);
    write_u32(platform::rel(0x80B7_7AC4usize), local_70);
    write_u32(platform::rel(0x80B7_7AC8usize), local_5c);
    write_u32(platform::rel(0x80B7_7ACCusize), local_60);
    write_u32(platform::rel(0x80B7_7AD0usize), local_64);
    write_u32(platform::rel(0x80B7_7AD4usize), local_50);
    write_u32(platform::rel(0x80B7_7AD8usize), local_54);
    write_u32(platform::rel(0x80B7_7ADCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7AB0u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_7AA0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B6_3010usize));
    let global_38 = read_u32(platform::rel(0x80B6_3014usize));
    let global_39 = read_u32(platform::rel(0x80B6_3018usize));
    let global_40 = read_u32(platform::rel(0x80B6_301Cusize));
    let global_41 = read_u32(platform::rel(0x80B6_3020usize));
    let global_42 = read_u32(platform::rel(0x80B6_3024usize));
    let global_43 = read_u32(platform::rel(0x80B6_3028usize));
    let global_44 = read_u32(platform::rel(0x80B6_302Cusize));
    let global_45 = read_u32(platform::rel(0x80B6_3030usize));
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
    method_call(platform::rel(0x80B7_7AF0u32), platform::rel(0x80B6_30ECu32), platform::rel(0x80B6_3028u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7AF0usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_7AFCusize), local_44);
    write_u32(platform::rel(0x80B7_7B00usize), local_48);
    write_u32(platform::rel(0x80B7_7B04usize), local_4c);
    write_u32(platform::rel(0x80B7_7B08usize), local_38);
    write_u32(platform::rel(0x80B7_7B0Cusize), local_3c);
    write_u32(platform::rel(0x80B7_7B10usize), local_40);
    write_u32(platform::rel(0x80B7_7B14usize), local_2c);
    write_u32(platform::rel(0x80B7_7B18usize), local_30);
    write_u32(platform::rel(0x80B7_7B1Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7AF0u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_7AE0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B6_3034usize));
    let global_47 = read_u32(platform::rel(0x80B6_3038usize));
    let global_48 = read_u32(platform::rel(0x80B6_303Cusize));
    let global_49 = read_u32(platform::rel(0x80B6_3040usize));
    let global_50 = read_u32(platform::rel(0x80B6_3044usize));
    let global_51 = read_u32(platform::rel(0x80B6_3048usize));
    let global_52 = read_u32(platform::rel(0x80B6_304Cusize));
    let global_53 = read_u32(platform::rel(0x80B6_3050usize));
    let global_54 = read_u32(platform::rel(0x80B6_3054usize));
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
    method_call(platform::rel(0x80B7_7B30u32), platform::rel(0x80B6_3114u32), platform::rel(0x80B6_304Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7B30usize), platform::rel(0x80B6_313Cu32));
    write_u32(platform::rel(0x80B7_7B3Cusize), local_20);
    write_u32(platform::rel(0x80B7_7B40usize), local_24);
    write_u32(platform::rel(0x80B7_7B44usize), local_28);
    write_u32(platform::rel(0x80B7_7B48usize), local_14);
    write_u32(platform::rel(0x80B7_7B4Cusize), local_18);
    write_u32(platform::rel(0x80B7_7B50usize), local_1c);
    write_u32(platform::rel(0x80B7_7B54usize), global_46);
    write_u32(platform::rel(0x80B7_7B58usize), local_c);
    write_u32(platform::rel(0x80B7_7B5Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_7B30u32), platform::rel(0x80AF_4BF0u32), platform::rel(0x80B7_7B20u32), local_c, global_46, local_1c, local_18, local_14);
    result_12
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF4C50` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80af4c50(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AF4CE0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af4ce0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80AF4DC0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80af4dc0(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF4DF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af4df0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF4E00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af4e00() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF4E10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af4e10() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF4E20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af4e20() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF4E30` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80af4e30(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AF4E90` (`d_enemiesNP`), 156 bytes.
pub unsafe fn create_80af4e90() -> u32 {
    let result = call1(0x8016_28C0, 0x578);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_3420u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_3420u32));
        call1(0x8016_A010, result.wrapping_add(0x540));
        write_u32(result.wrapping_add(0x540) as usize, platform::rel(0x80B6_36A0u32));
        let global = read_f32(platform::rel(0x80B3_1400usize));
        write_f32(result.wrapping_add(0x54C) as usize, global);
        write_f32(result.wrapping_add(0x550) as usize, global);
        write_u32(result.wrapping_add(0x554) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x558) as usize, 0xFF);
        call2(0x8008_F140, result.wrapping_add(0x55C), 0xFFFF_FFFF);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80AF4F30` (`d_enemiesNP`), 96 bytes.
pub unsafe fn destroy_80af4f30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5120` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_8005f900_80af5120(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8005_F900, 0);
    let result_2 = call1(0x8005_F900, 1);
    let result_3 = call1(0x8005_F900, 2);
    let result_4 = call1(0x8005_F900, 3);
    call3(platform::rel(0x80AF_5040usize), this as u32, result, 0);
    call3(platform::rel(0x80AF_5040usize), this as u32, result_2, 1);
    call3(platform::rel(0x80AF_5040usize), this as u32, result_3, 2);
    call3(platform::rel(0x80AF_5040usize), this as u32, result_4, 3);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_572 = read_u16(this + 0x572) as i16 as u32;
    write_u16(stack + 4, field_572 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global = read_f32(platform::rel(0x80B3_140Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_1410usize));
    let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 8) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 8) as u32, (this + 0x7C) as u32);
    let field_572_2 = u32::from(read_u16(this + 0x572));
    write_u16(stack, 0u32.wrapping_sub(field_572_2) as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    let field_572_3 = u32::from(read_u16(this + 0x572));
    write_u16(this + 0x572, field_572_3.wrapping_add(0x190) as u16);
    call3(0x8016_A170, (this + 0x540) as u32, (this + 0x7C) as u32, field_572_3);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AF5250` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80af5250(this: usize) -> u32 {
    let object_540 = read_u32(this + 0x540) as usize;
    let method = read_u32(object_540 + 0x14) as usize;
    call1(method, (this + 0x540) as u32);
    1
}

/// Calls `0x80007860`.
///
/// # Original (untabled)
/// - Address: `0x80AF52E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80007860_80af52e0(arg3: u32) -> u32 {
    let result = call1(0x8000_7860, arg3);
    result
}

/// Calls `0x80007860`.
///
/// # Original (untabled)
/// - Address: `0x80AF52F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80007860_80af52f0(arg3: u32) -> u32 {
    let result = call1(0x8000_7860, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5300` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8008f170_80af5300(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_F170, arg3.wrapping_add(0x55C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x540) != 0 {
            if arg3.wrapping_add(0x540) != 0 {
                if arg3.wrapping_add(0x540) != 0 {
                    call2(0x8016_A030, arg3.wrapping_add(0x540), 0);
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
/// - Address: `0x80AF5390` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80af5390() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_36D8u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AF53E0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80af53e0() -> u32 {
    let result = call1(0x8016_28C0, 0x528);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_36D8u32));
    }
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF56F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af56f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF5700` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af5700() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5710` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80af5710(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AF5770` (`d_enemiesNP`), 48 bytes.
pub unsafe fn create_80af5770() -> u32 {
    let result = call1(0x8016_28C0, 0x650);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x80AF_57A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5810` (`d_enemiesNP`), 532 bytes.
pub unsafe fn step_through_80af5d80_80af5810(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80AF_5D80usize), this as u32);
    write_u32(stack + 0x14, result);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_1458usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_1458usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x80B3_1438usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let method_call = platform::guest_fn!(platform::rel(0x80AF_5D70usize), fn(u32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, fsubs(local_18, global), global as f32);
    write_u32(stack + 0x1C, result_2);
    let field_4 = read_u32(this + 4);
    write_u32(stack + 0x18, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_1458usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_1458usize) + 4)));
    let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    let global_4 = read_f32(platform::rel(0x80B3_1438usize));
    let global_5 = read_f32(platform::rel(0x80B3_143Cusize));
    write_f32(stack + 4, (f64::from(global_2) * f64::from(fsubs(local_18, global))) as f32);
    write_f32(stack + 8, global_5);
    write_f32(stack, (f64::from(global_4) * f64::from(fsubs(local_20, global_3))) as f32);
    if field_4 >> 24 == 1 {
        let global_6 = read_f32(platform::rel(0x80B3_1440usize));
        write_f32(this + 0xB4, global_6);
    } else {
        if field_4 >> 24 == 2 {
            let global_7 = read_f32(platform::rel(0x80B3_1444usize));
            write_f32(this + 0xB4, global_7);
        } else {
            let global_8 = read_f32(platform::rel(0x80B3_1448usize));
            write_f32(this + 0xB4, global_8);
        }
    }
    let local_8 = read_f32(stack);
    let global_9 = read_f32(platform::rel(0x80B3_144Cusize));
    let local_c = read_f32(stack + 4);
    let global_10 = read_f32(platform::rel(0x80B3_1438usize));
    let global_11 = read_f32(platform::rel(0x80B3_1450usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xDC, local_8);
    write_f32(this + 0xE0, local_c);
    write_f32(this + 0xE4, local_10);
    write_f32(this + 0x558, global_11);
    write_f32(this + 0x550, (f64::from(global_9) * f64::from(local_8)) as f32);
    write_f32(this + 0x554, (f64::from(global_9) * f64::from(local_c)) as f32);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_10) * f64::from((f64::from(global_9) * f64::from(local_8)) as f32)) as f32)));
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from((f64::from(global_9) * f64::from(local_c)) as f32)));
    write_f32(this + 0xD0, global_11);
    write_f32(this + 0xD4, (f64::from(global_10) * f64::from((f64::from(global_9) * f64::from(local_c)) as f32)) as f32);
    let method_call = platform::guest_fn!(platform::rel(0x80AF_5D90usize), fn(u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, fsubs(f64::from(field_b0), f64::from((f64::from(global_9) * f64::from(local_c)) as f32)), fadds(f64::from(field_ac), f64::from((f64::from(global_10) * f64::from((f64::from(global_9) * f64::from(local_8)) as f32)) as f32)), (f64::from(global_10) * f64::from((f64::from(global_9) * f64::from(local_8)) as f32)) as f32, local_10, (f64::from(global_9) * f64::from(local_c)) as f32, (f64::from(global_9) * f64::from(local_8)) as f32, global_11, local_c);
    write_u8(this + 0x64C, result_3 as u8);
    call1(platform::rel(0x80AF_5DA0usize), this as u32);
    let field_550 = read_f32(this + 0x550);
    let global_12 = read_f32(platform::rel(0x80B3_1438usize));
    let field_554 = read_f32(this + 0x554);
    let global_13 = read_f32(platform::rel(0x80B3_1450usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x55C) as u32, this as u32, 0, 0, 0, 3, 0, 0, (f64::from(global_12) * f64::from(-field_550)) as f32, field_554, (f64::from(global_12) * f64::from(field_550)) as f32, global_13);
    write_u32(this + 0x62C, 1);
    call1(0x8007_F900, (this + 0x55C) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_7B70u32));
    let field_550_2 = read_f32(this + 0x550);
    let field_554_2 = read_f32(this + 0x554);
    let chosen: f32;
    if field_550_2 > field_554_2 {
        let global_14 = read_f32(platform::rel(0x80B3_144Cusize));
        chosen = fadds(f64::from(global_14), f64::from(field_550_2));
    } else {
        let global_15 = read_f32(platform::rel(0x80B3_144Cusize));
        chosen = fadds(f64::from(global_15), f64::from(field_554_2));
    }
    let field_38e = u32::from(read_u8(this + 0x38E));
    let global_16 = read_f32(platform::rel(0x80B3_1438usize));
    let field_554_3 = read_f32(this + 0x554);
    let global_17 = read_f32(platform::rel(0x80B3_1450usize));
    write_f32(this + 0x320, global_17);
    write_f32(this + 0x324, (f64::from(global_16) * f64::from(field_554_3)) as f32);
    write_f32(this + 0x318, chosen);
    write_f32(this + 0x31C, chosen);
    write_u8(this + 0x38E, (field_38e & 0xF7) as u8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5A30` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_8007fda0_80af5a30(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x55C) as u32);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5A80` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_8006ced0_80af5a80(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_640 = read_u32(this + 0x640);
    if field_640 != 0 {
        call2(0x8006_CED0, (stack + 0xC) as u32, this as u32);
        let local_14 = read_f32(stack + 0xC);
        let local_18 = read_f32(stack + 0x10);
        let local_1c = read_f32(stack + 0x14);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, local_14, local_18, local_1c);
        let field_102 = u32::from(read_u16(this + 0x102));
        write_u16(stack + 8, field_102 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
        let field_100 = u32::from(read_u16(this + 0x100));
        write_u16(stack + 4, field_100 as u16);
        call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
        let field_104 = u32::from(read_u16(this + 0x104));
        write_u16(stack, field_104 as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF5B50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af5b50() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5B60` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_8007f950_80af5b60(this: usize) -> u32 {
    let result = call1(0x8007_F950, (this + 0x55C) as u32);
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
/// - Address: `0x80AF5BC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af5bc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF5BD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af5bd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF5C40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af5c40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF5C50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af5c50() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF5F50` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80af5f50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x55C), 0xFFFF_FFFF);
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
/// - Address: `0x80AF61F0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80af61f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AF6280` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af6280(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80AF63D0`.
///
/// # Original (untabled)
/// - Address: `0x80AF6380` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_80af63d0_80af6380(this: usize) -> u32 {
    call1(platform::rel(0x80AF_63D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_1468usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    1
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x80AF63E0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_80af63e0(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF6410` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af6410() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF6420` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af6420() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF6430` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af6430() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF6440` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80af6440(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AF64C0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn create_80af64c0() -> u32 {
    let result = call1(0x8016_28C0, 0x7F8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_4070u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_4070u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_9CD0, result.wrapping_add(0x584));
        call1(0x8016_8D10, result.wrapping_add(0x5C4));
        write_u32(result.wrapping_add(0x5C4) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x5FC));
        write_u32(result.wrapping_add(0x5FC) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x634) as usize, 0);
        write_u32(result.wrapping_add(0x638) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x63C) as usize, 0);
        write_u32(result.wrapping_add(0x640) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x644));
        write_u32(result.wrapping_add(0x638) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x660) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x664));
        write_u32(result.wrapping_add(0x664) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x778) as usize, 0);
        write_u32(result.wrapping_add(0x77C) as usize, 0);
        write_u8(result.wrapping_add(0x780) as usize, 0);
        write_u8(result.wrapping_add(0x781) as usize, 0);
        write_u32(result.wrapping_add(0x784) as usize, 0);
        write_u32(result.wrapping_add(0x788) as usize, 0);
        write_u32(result.wrapping_add(0x78C) as usize, 0);
        write_u32(result.wrapping_add(0x790) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x794) as usize, 0);
        write_u32(result.wrapping_add(0x798) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x79C));
        write_u32(result.wrapping_add(0x790) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x7B8) as usize, 0);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF65F0` (`d_enemiesNP`), 348 bytes.
pub unsafe fn step_through_80af6ed0_80af65f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x7E4, field_4 & 0xF);
    call1(platform::rel(0x80AF_6ED0usize), this as u32);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x80B3_14CCusize));
    let global_2 = read_f32(platform::rel(0x80B3_14C4usize));
    let global_3 = read_f32(platform::rel(0x80B3_1494usize));
    let global_4 = read_f32(platform::rel(0x80B3_1490usize));
    let global_5 = read_f32(platform::rel(0x80B3_149Cusize));
    let global_6 = read_f32(platform::rel(0x80B3_1498usize));
    let global_7 = read_f32(platform::rel(0x80B3_14C8usize));
    write_u8(this + 0x348, result_2 as u8);
    write_u8(this + 0x36D, 0);
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_5);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_7);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_14A0u32), platform::rel(0x80B3_1490u32), global_7, global_2, global_5, global_6, global_3, global_4);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_8 = read_f32(platform::rel(0x80B3_14C4usize));
    let global_9 = read_f32(platform::rel(0x80B3_14D0usize));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_f32(this + 0x7BC, global_8);
    write_f32(this + 0x7C0, global_8);
    write_f32(this + 0x7C4, global_9);
    write_f32(this + 0x7C8, global_9);
    write_u8(this + 0x1E6, 1);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, 0x8042_C1A4, global_8);
    let field_7bc = read_f32(this + 0x7BC);
    let field_7c0 = read_f32(this + 0x7C0);
    let field_7c4 = read_f32(this + 0x7C4);
    let field_7c8 = read_f32(this + 0x7C8);
    write_f32(this + 0x164, field_7bc);
    write_f32(this + 0x168, field_7c0);
    write_f32(this + 0x16C, field_7c4);
    write_f32(this + 0x170, field_7c8);
    write_u32(this + 0x7EC, 0);
    write_u32(this + 0x7E8, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_7BF0u32), field_7c4, field_7c0, field_7bc);
    let global_10 = read_f32(platform::rel(0x80B3_14C4usize));
    write_f32(this + 0x320, global_10);
    write_f32(this + 0x324, global_10);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF6750` (`d_enemiesNP`), 240 bytes.
pub unsafe fn step_through_80af6cd0_80af6750(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    let object_584 = read_u32(this + 0x584) as usize;
    let method_5 = read_u32(object_584 + 0x1C) as usize;
    call1(method_5, (this + 0x584) as u32);
    let object_790 = read_u32(this + 0x790) as usize;
    let method_3 = read_u32(object_790 + 0x14) as usize;
    call1(method_3, (this + 0x790) as u32);
    call1(platform::rel(0x80AF_6CD0usize), this as u32);
    let field_7cc = read_f32(this + 0x7CC);
    let field_ac = read_f32(this + 0xAC);
    let field_7d0 = read_f32(this + 0x7D0);
    let field_b0 = read_f32(this + 0xB0);
    let field_7c4 = read_f32(this + 0x7C4);
    let field_7c8 = read_f32(this + 0x7C8);
    write_f32(this + 0x7BC, fsubs(f64::from(field_7cc), f64::from(field_ac)));
    write_f32(this + 0x7C0, fsubs(f64::from(field_7d0), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(field_7cc), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from(field_7d0), f64::from(field_b0)));
    write_f32(this + 0x16C, field_7c4);
    write_f32(this + 0x170, field_7c8);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_2 + 0x28) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x394) as u32, field_7c4, fsubs(f64::from(field_7d0), f64::from(field_b0)), fsubs(f64::from(field_7cc), f64::from(field_ac)));
    let vtable = read_u32(result_5 as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_6 = call2(method_4, result_5, 0x8035_7BF4);
    if (0u32.wrapping_sub(result_6) | result_6) >> 31 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF68A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af68a0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF68B0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80af68b0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80AF6920` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80af6920(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80AF69A0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80af69a0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF6A20` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_8016c890_80af6a20(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7e0 = read_f32(this + 0x7E0);
    let field_7dc = read_f32(this + 0x7DC);
    let field_7d8 = read_f32(this + 0x7D8);
    write_f32(stack + 0x14, field_7d8);
    write_f32(stack + 0x18, field_7dc);
    write_f32(stack + 0x1C, field_7e0);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack + 8, field_dc);
    write_f32(stack + 0xC, field_e0);
    write_f32(stack + 0x10, field_e4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B6_3F64u32), 0, (stack + 0x14) as u32, 0, (stack + 8) as u32, field_e0, field_dc);
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method_2, object_4 as u32);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let field_0 = u32::from(read_u8(result_2 as usize));
    let method = read_u32(object_60_2 + 0x3E8) as usize;
    let result_3 = call1(method, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result_3 as i8 as u32, 0);
    let result_5 = call1(0x8009_F630, object_4 as u32);
    let global = read_f32(0x8042_CC88);
    let global_2 = read_u32(0x8042_A050);
    let global_3 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_2, this as u32, result_5, field_0, global, global_3);
    let global_4 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_4, 0x1E5, stack as u32, 0);
    call2(0x8006_4D10, this as u32, 1);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF6C70` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80168fe0_80af6c70(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_14C4usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x5C4) as u32, global);
    let field_7ec = read_u32(this + 0x7EC);
    let chosen: u32;
    if field_7ec == 1 {
        let global_2 = read_f32(platform::rel(0x80B3_14DCusize));
        let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
        let result_2 = method_call((this + 0x638) as u32, 0, global_2);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Writes fixed values, starting at `+0x7F0`.
///
/// # Original (untabled)
/// - Address: `0x80AF7310` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_7f0_80af7310(this: usize) {
    write_u16(this + 0x7F0, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF7320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af7320() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80AF73D0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80af73d0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AF7400` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80af7400(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF7430` (`d_enemiesNP`), 240 bytes.
pub unsafe fn step_through_801676a0_80af7430(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8016_76A0, (this + 0x790) as u32, 0xFFFF_FFFF);
        if ((this + 0x664) as u32) != 0 {
            write_u32(this + 0x664, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x664) as u32, 0x8032_9958);
            if ((this + 0x664) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x664) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x638) as u32, 0xFFFF_FFFF);
        if ((this + 0x5FC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x5FC) as u32, 0);
        }
        if ((this + 0x5C4) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x5C4) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x584) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80AF7690` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80af7690(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AF7720` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af7720(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF78B0` (`d_enemiesNP`), 524 bytes.
pub unsafe fn step_through_800b0fd0_80af78b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_14ECusize));
    write_f32(this + 0xB4, global);
    let field_ac = read_f32(this + 0xAC);
    write_u8(this + 0x7D1, 0);
    let field_b0 = read_f32(this + 0xB0);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_2 = read_u32(0x8042_9F30);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let method_call = platform::guest_fn!(0x800B_0FD0, fn(u32, u32, f32, f32) -> u32);
    let result = method_call(global_2, field_120e, field_ac, field_b0);
    if result & 0xFFFF != 0 {
        let pointer_2 = read_u32(0x8042_9D14) as usize;
        let field_0 = u32::from(read_u8(pointer_2));
        write_u8(pointer_2, (field_0 | 1) as u8);
        write_u8(this + 0x7D1, 1);
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x7C8, field_4 & 3);
    call1(platform::rel(0x80AF_7CA0usize), this as u32);
    let field_7d1 = u32::from(read_u8(this + 0x7D1));
    let global_3 = read_f32(platform::rel(0x80B3_14F0usize));
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_4 = read_f32(platform::rel(0x80B3_14F4usize));
    let global_5 = read_f32(platform::rel(0x80B3_14F8usize));
    let global_6 = read_f32(platform::rel(0x80B3_14FCusize));
    let global_7 = read_f32(platform::rel(0x80B3_1500usize));
    write_f32(this + 0x7BC, field_ac_2);
    write_f32(this + 0x7C0, field_b0_2);
    write_f32(this + 0x7C4, field_b4);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_f32(this + 0x7B0, global_3);
    write_f32(this + 0x7B4, global_3);
    write_f32(this + 0x7B8, global_3);
    write_f32(this + 0x794, global_4);
    write_f32(this + 0x798, global_5);
    write_f32(this + 0x79C, global_6);
    write_f32(this + 0x7A0, global_7);
    if field_7d1 != 0 {
        write_u32(this + 0x7A4, 0);
        write_u32(this + 0x7A8, 0);
        write_u32(this + 0x7AC, 0);
    } else {
        write_u32(this + 0x7A4, 0x8002_0BF0);
        write_u32(this + 0x7A8, 0x8002_0E70);
        write_u32(this + 0x7AC, 0x8002_1010);
    }
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x794) as u32, 3, field_38f, (this + 0x7B0) as u32, global_6, global_5, global_4, global_3, field_b4, field_b0_2, field_ac_2);
    let field_7d1_2 = u32::from(read_u8(this + 0x7D1));
    if field_7d1_2 != 0 {
        write_u32(this + 0x604, 0x60);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_7C70u32));
    } else {
        write_u32(this + 0x604, 0x260);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B7_7C2Cu32));
    }
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call4(0x8007_F900, (this + 0x534) as u32, 0x8002_11A0, 0x8002_1170, 0x8002_1180);
    write_u32(this + 0x134, 1);
    let field_b0_3 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32) -> u32);
    method_call(this as u32, field_b0_3);
    write_u8(this + 0x68A, 0);
    call1(platform::rel(0x80AF_7B20usize), this as u32);
    let global_8 = read_f32(platform::rel(0x80B3_1500usize));
    write_f32(this + 0x320, global_8);
    write_f32(this + 0x324, global_8);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF7AC0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_8007fda0_80af7ac0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(platform::rel(0x80AF_7BA0usize), this as u32);
    call1(0x8002_17B0, this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF8330` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af8330() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF8340` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af8340() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8350` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80af7e80_80af8350(this: usize) -> u32 {
    let result = call1(platform::rel(0x80AF_7E80usize), this as u32);
    let chosen: u32;
    if result == 0 {
        call1(platform::rel(0x80AF_8150usize), this as u32);
        let object_768 = read_u32(this + 0x768) as usize;
        let method = read_u32(object_768 + 0x14) as usize;
        let result_3 = call1(method, (this + 0x768) as u32);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF83A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af83a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF83B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af83b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF83C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af83c0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF83D0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_801676a0_80af83d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x768), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x73C), 0xFFFF_FFFF);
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8480` (`d_enemiesNP`), 476 bytes.
pub unsafe fn step_through_80af78a0_80af8480() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_46F0usize));
    let global_2 = read_u32(platform::rel(0x80B6_46F4usize));
    let global_3 = read_u32(platform::rel(0x80B6_46F8usize));
    let global_4 = read_u32(platform::rel(0x80B6_46FCusize));
    let global_5 = read_u32(platform::rel(0x80B6_4700usize));
    let global_6 = read_u32(platform::rel(0x80B6_4704usize));
    let global_7 = read_u32(platform::rel(0x80B6_4708usize));
    let global_8 = read_u32(platform::rel(0x80B6_470Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_4710usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80AF_78A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B6_4708u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_7C2Cu32), platform::rel(0x80B6_4738u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7C38usize), local_44);
    write_u32(platform::rel(0x80B7_7C3Cusize), local_48);
    write_u32(platform::rel(0x80B7_7C40usize), local_4c);
    write_u32(platform::rel(0x80B7_7C44usize), local_38);
    write_u32(platform::rel(0x80B7_7C48usize), local_3c);
    write_u32(platform::rel(0x80B7_7C4Cusize), local_40);
    write_u32(platform::rel(0x80B7_7C50usize), local_2c);
    write_u32(platform::rel(0x80B7_7C54usize), local_30);
    write_u32(platform::rel(0x80B7_7C58usize), local_34);
    write_u32(platform::rel(0x80B7_7C2Cusize), platform::rel(0x80B6_477Cu32));
    write_u32(platform::rel(0x80B7_7C5Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7C2Cu32), platform::rel(0x80AF_86C0u32), platform::rel(0x80B7_7C20u32), platform::rel(0x80B6_477Cu32), local_30, local_2c, local_40, local_3c);
    let global_10 = read_u32(platform::rel(0x80B6_4714usize));
    let global_11 = read_u32(platform::rel(0x80B6_4718usize));
    let global_12 = read_u32(platform::rel(0x80B6_471Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_4720usize));
    let global_14 = read_u32(platform::rel(0x80B6_4724usize));
    let global_15 = read_u32(platform::rel(0x80B6_4728usize));
    let global_16 = read_u32(platform::rel(0x80B6_472Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_4730usize));
    let global_18 = read_u32(platform::rel(0x80B6_4734usize));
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
    method_call(platform::rel(0x80B7_7C70u32), platform::rel(0x80B6_4758u32), platform::rel(0x80B6_472Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7C70usize), platform::rel(0x80B6_47B0u32));
    write_u32(platform::rel(0x80B7_7C7Cusize), local_20);
    write_u32(platform::rel(0x80B7_7C80usize), local_24);
    write_u32(platform::rel(0x80B7_7C84usize), local_28);
    write_u32(platform::rel(0x80B7_7C88usize), local_14);
    write_u32(platform::rel(0x80B7_7C8Cusize), local_18);
    write_u32(platform::rel(0x80B7_7C90usize), local_1c);
    write_u32(platform::rel(0x80B7_7C94usize), global_10);
    write_u32(platform::rel(0x80B7_7C98usize), local_c);
    write_u32(platform::rel(0x80B7_7C9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B7_7C70u32), platform::rel(0x80AF_8660u32), platform::rel(0x80B7_7C60u32), local_c, global_10, local_1c, local_18, local_14);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8720` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80af8800_80af8720(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AF_8800usize), field_30);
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
/// - Address: `0x80AF8970` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af8970(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8AF0` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_8008c3e0_80af8af0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x802E_E810);
    let global_2 = read_f32(0x802E_E814);
    let global_3 = read_f32(0x802E_E818);
    let global_4 = read_f32(0x802E_E81C);
    let global_5 = u32::from(read_u8(0x802E_E820));
    let global_6 = u32::from(read_u8(0x802E_E821));
    let global_7 = read_u32(0x802E_E824);
    let global_8 = read_u32(0x802E_E828);
    let global_9 = u32::from(read_u16(0x802E_E82C));
    let global_10 = read_u32(0x802E_E830);
    write_f32(this + 0x5F0, global);
    write_f32(this + 0x5F4, global_2);
    write_f32(this + 0x5F8, global_3);
    write_f32(this + 0x5FC, global_4);
    write_u8(this + 0x600, global_5 as u8);
    write_u8(this + 0x601, global_6 as u8);
    write_u32(this + 0x604, global_7);
    write_u32(this + 0x608, global_8);
    write_u16(this + 0x60C, global_9 as u16);
    write_u32(this + 0x610, global_10);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, (this + 0x5F0) as u32, global_9, global_8, global_7, global_6, global_5, global_3, global_2, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_11 = read_u32(0x802E_E7A0);
    let global_12 = read_u32(0x802E_E7B0);
    let global_13 = read_u32(0x802E_E7C0);
    let global_14 = read_u32(0x802E_E7A4);
    let global_15 = read_u32(0x802E_E7A8);
    let global_16 = read_u32(0x802E_E7B4);
    let global_17 = read_u32(0x802E_E7B8);
    let global_18 = read_u32(0x802E_E7BC);
    let global_19 = read_u32(0x802E_E7C4);
    let global_20 = read_u32(0x802E_E7C8);
    let global_21 = read_u32(0x802E_E7CC);
    write_u32(this + 0x614, global_11);
    write_u32(this + 0x618, global_14);
    write_u32(this + 0x61C, global_15);
    write_u32(this + 0x620, global_12);
    write_u32(this + 0x624, global_16);
    write_u32(this + 0x628, global_17);
    write_u32(this + 0x62C, global_18);
    write_u32(this + 0x630, global_13);
    write_u32(this + 0x634, global_19);
    write_u32(this + 0x638, global_20);
    write_u32(this + 0x63C, global_21);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x620) as u32, (this + 0x614) as u32, (this + 0x630) as u32, global_20, global_19, 0x802E_E7C0);
    let field_ac = read_f32(this + 0xAC);
    let global_22 = read_f32(platform::rel(0x80B3_1580usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x238, field_ac);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global_22)));
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0xAC) as u32, field_b0, field_ac);
    write_u8(this + 0x348, result_4 as u8);
    write_u8(this + 0x7C4, 1);
    call4(0x800B_86F0, (this + 0x484) as u32, 0, 1, 4);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 16) & 1 == 0 {
        let result_6 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
        if result_6 == 0 {
            let result_7 = call2(0x8006_4740, this as u32, stack as u32);
            let chosen: u32;
            if result_7 != 0 {
                let result_8 = call2(platform::rel(0x80AF_8CD0usize), this as u32, result_7);
                chosen = result_8;
            } else {
                let result_9 = call2(0x8006_4D10, this as u32, 0);
                chosen = result_9;
            }
            return chosen;
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_10 = call2(method, this as u32, platform::rel(0x80B7_7CB0u32));
    result_10
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8E60` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_80168fe0_80af8e60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x3C) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x10) as usize;
    let result_2 = call2(method_3, result, 0x8035_3CA8);
    if result_2 == 0 {
        let vtable_2 = read_u32(result as usize) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_3 = call2(method_2, result, 0x8035_3DA8);
        if result_3 == 0 {
            let vtable_3 = read_u32(result as usize) as usize;
            let method_4 = read_u32(vtable_3 + 0x10) as usize;
            let result_4 = call2(method_4, result, platform::rel(0x80B7_7CB0u32));
            if result_4 == 0 {
                let vtable_4 = read_u32(result as usize) as usize;
                let method_5 = read_u32(vtable_4 + 0x10) as usize;
                let result_5 = call2(method_5, result, platform::rel(0x80B7_7CF0u32));
                if result_5 == 0 {
                    return result_5;
                }
            }
        }
    }
    let global = read_f32(platform::rel(0x80B3_158Cusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x83C) as u32, global);
    result_6
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF8F50` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_virtual_80af8f50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, 0x8035_3CA8);
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, 0x8035_3DA8);
        chosen = result_3;
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_4 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_5 = call2(method_6, result_4, platform::rel(0x80B7_7CB0u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0xD4) as usize;
            let result_6 = call2(method_5, this as u32, platform::rel(0x80B7_7CF0u32));
            chosen_2 = result_6;
        } else {
            chosen_2 = result_5;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF9030` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_8003e530_80af9030(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_7CB0u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x80B7_7CF0u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let result_5 = call1(0x8003_E530, this as u32);
            return result_5;
        }
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd4948 = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_4948)) as usize) as i16 as u32;
    let field_7f4cea90 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_1570u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7fbd4948) as u16);
    let result_6 = call4(0x802D_E514, field_7f4cea90, 0x8042_B6B8, field_348 << 1, field_102);
    let field_102_2 = read_u16(this + 0x102) as i16 as u32;
    let result_7 = call1(0x802D_E514, field_102_2);
    if (result_7 as i32) <= (result_6 as i32) {
        write_u16(this + 0x102, field_7f4cea90 as u16);
        return 1;
    }
    0
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80AF9150` (`d_enemiesNP`), 32 bytes.
pub unsafe fn test_state_80af9150(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    if field_77c == 3 {
        return 1;
    }
    let field_274 = read_u32(this + 0x274);
    field_274 & 0x001F_E000
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF93B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af93b0() {
}

/// Stores 4 fields, starting at `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x80AF9590` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_114_80af9590(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_158Cusize));
    write_f32(this + 0x114, global);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF0, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AF95C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af95c0() {
}

/// Calls `0x8003B3E0`.
///
/// # Original (untabled)
/// - Address: `0x80AF9680` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003b3e0_80af9680(arg3: u32) -> u32 {
    let result = call1(0x8003_B3E0, arg3);
    result
}

/// Calls `0x8003B6F0`.
///
/// # Original (untabled)
/// - Address: `0x80AF9690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003b6f0_80af9690(arg3: u32) -> u32 {
    let result = call1(0x8003_B6F0, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF96A0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_8003b830_80af96a0(this: usize) -> u32 {
    let result = call1(0x8003_B830, this as u32);
    let field_f4 = read_f32(this + 0xF4);
    let global = read_f32(platform::rel(0x80B3_158Cusize));
    let chosen: u32;
    if global == field_f4 {
        let method_call = platform::guest_fn!(0x8007_0CB0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x1EC) as u32, global);
        let chosen_2: u32;
        if result_2 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            write_u16(this + 0x894, 2);
            let field_7f4cea88 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1578u32))) as usize);
            write_f32(this + 0xE8, field_7f4cea88);
            let global_2 = read_f32(platform::rel(0x80B3_158Cusize));
            write_f32(this + 0xF4, field_7f4cea88);
            let method_call = platform::guest_fn!(0x8003_EB50, fn(u32, u32, f32) -> u32);
            method_call(this as u32, 2, global_2);
            let field_284 = u32::from(read_u8(this + 0x284));
            let result_4 = call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0x620) as u32, (this + 0x614) as u32, (this + 0x630) as u32);
            write_u8(this + 0x284, (field_284 as i8 as u32) as u8);
            chosen_2 = result_4;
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
/// - Address: `0x80AF9750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80af9750() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AF9760` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80af9760() -> u32 {
    1
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80AF9770` (`d_enemiesNP`), 44 bytes.
pub unsafe fn test_state_80af9770(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    let chosen: u32;
    if field_77c == 2 {
        let field_4 = read_u32(this + 4);
        let chosen_2: u32;
        if (field_4 >> 4) & 1 == 1 {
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

/// Reads the field at `+0x7C4`.
///
/// # Original (untabled)
/// - Address: `0x80AF97A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_7c4_80af97a0(this: usize) -> u32 {
    let field_7c4 = u32::from(read_u8(this + 0x7C4));
    field_7c4.leading_zeros() >> 5
}

/// Calls `0x8003DF50`.
///
/// # Original (untabled)
/// - Address: `0x80AF97B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003df50_80af97b0(arg3: u32) -> u32 {
    let result = call1(0x8003_DF50, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AF97C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80af97c0() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF97D0` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8016d4b0_80af97d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x89C) as u32) != 0 {
                if ((this + 0x89C) as u32) != 0 {
                    write_u32(this + 0x89C, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x89C) as u32, 0x8032_9958);
                    if ((this + 0x89C) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x89C) as u32, 0);
                    }
                }
            }
            call2(0x8016_A340, (this + 0x878) as u32, 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AF9C10` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80af9cf0_80af9c10(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AF_9CF0usize), field_30);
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
/// - Address: `0x80AF9E60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80af9e60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFA190` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_80afa3f0_80afa190(this: usize) -> u32 {
    call1(platform::rel(0x80AF_A3F0usize), this as u32);
    call1(platform::rel(0x80AF_A4C0usize), this as u32);
    let result_3 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u32(this + 0x52C, result_3);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_5 = read_u32(object_394 + 0x10) as usize;
    call1(method_5, (this + 0x394) as u32);
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_5 = call1(method_3, (this + 0x394) as u32);
        let vtable = read_u32(result_5 as usize) as usize;
        let method_4 = read_u32(vtable + 0x14) as usize;
        let result_6 = call2(method_4, result_5, platform::rel(0x80B7_7EB8u32));
        if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
            let pointer = read_u32(0x8042_9F10) as usize;
            let field_174 = read_u32(pointer + 0x174);
            if field_174 == 0 {
                let field_534 = u32::from(read_u8(this + 0x534));
                if field_534 != 0 {
                    call1(platform::rel(0x80AF_B9A0usize), this as u32);
                    write_u8(this + 0x534, 0);
                }
            }
        }
    }
    let object_394_3 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_3 + 0x28) as usize;
    let result_8 = call1(method, (this + 0x394) as u32);
    let vtable_2 = read_u32(result_8 as usize) as usize;
    let method_2 = read_u32(vtable_2 + 0x14) as usize;
    let result_9 = call2(method_2, result_8, platform::rel(0x80B7_7EB8u32));
    if (0u32.wrapping_sub(result_9) | result_9) >> 31 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFA2B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80afa2b0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFA2C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afa2c0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFA2D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80afa2d0() -> u32 {
    1
}

/// Stores 4 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AFA590` (`d_enemiesNP`), 140 bytes.
pub unsafe fn copy_into_348_80afa590(this: usize, arg4: usize, value1: f32) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_5c = read_f32(arg4 + 0x5C);
    if field_348 == 1 {
        let global = read_f32(platform::rel(0x80B3_163Cusize));
        if field_5c > global {
            let global_2 = read_f32(platform::rel(0x80B3_163Cusize));
            let field_e8 = read_f32(this + 0xE8);
            write_u8(this + 0x348, ((((u32::from(field_5c >= global_2)).leading_zeros()) >> 5) & 0xFF) as u8);
            if (((u32::from(field_5c >= global_2)).leading_zeros()) >> 5) & 0xFF == (((u32::from(field_e8 >= global_2)).leading_zeros()) >> 5) & 0xFF {
                return global_2;
            }
            write_f32(this + 0xE8, -field_e8);
            return global_2;
        }
    }
    if field_348 != 0 {
        return value1;
    }
    let global_3 = read_f32(platform::rel(0x80B3_163Cusize));
    if !(field_5c < global_3) {
        return value1;
    }
    let global_4 = read_f32(platform::rel(0x80B3_163Cusize));
    let field_e8_2 = read_f32(this + 0xE8);
    write_u8(this + 0x348, ((((u32::from(field_5c >= global_4)).leading_zeros()) >> 5) & 0xFF) as u8);
    if (((u32::from(field_5c >= global_4)).leading_zeros()) >> 5) & 0xFF == (((u32::from(field_e8_2 >= global_4)).leading_zeros()) >> 5) & 0xFF {
        return global_4;
    }
    write_f32(this + 0xE8, -field_e8_2);
    global_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFA620` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80afa620(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFA8A0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_8006ced0_80afa8a0(arg3: u32, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_f32(platform::rel(0x80B3_163Cusize));
    let field_e8 = read_f32(object_4 + 0xE8);
    let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, f32) -> u32);
    method_call((stack + 0x14) as u32, arg3, field_e8);
    let global_2 = read_u32(0x8042_9D40);
    call5(0x8006_6630, global_2, (stack + 0x14) as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    call1(method, object_4 as u32);
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global_3 = read_f32(platform::rel(0x80B3_1658usize));
    write_f32(stack, field_90);
    write_f32(stack + 4, field_94);
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, global_3);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(arg3, (stack + 8) as u32, field_94, field_90);
    let field_134 = read_u32(object_4 + 0x134);
    call3(0x8006_5B80, object_4 as u32, field_134, 0);
    let field_134_2 = read_u32(object_4 + 0x134);
    write_u32(object_4 + 0x134, field_134_2.wrapping_add(1));
    if (field_134_2.wrapping_add(1) as i32) >= (8u32 as i32) {
        write_u32(object_4 + 0x134, 8);
    }
    let field_134_3 = read_u32(object_4 + 0x134);
    call3(platform::rel(0x80AF_B560usize), arg3, object_4 as u32, field_134_3);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFA9C0` (`d_enemiesNP`), 388 bytes.
pub unsafe fn step_through_80064a30_80afa9c0(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global = read_f32(platform::rel(0x80B3_1658usize));
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, field_90);
    write_f32(stack + 0x14, field_94);
    write_f32(stack + 0x18, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0x10) as u32, field_94, field_90);
    let chosen: u32;
    if field_0 < 4 {
        let field_134 = read_u32(object_4 + 0x134);
        call3(0x8006_5B80, object_4 as u32, field_134, 0);
        let field_134_2 = read_u32(object_4 + 0x134);
        write_u32(object_4 + 0x134, field_134_2.wrapping_add(1));
        if (field_134_2.wrapping_add(1) as i32) >= (8u32 as i32) {
            write_u32(object_4 + 0x134, 8);
        }
        let field_134_3 = read_u32(object_4 + 0x134);
        chosen = field_134_3;
    } else {
        let global_2 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global_2, 0x17B, stack as u32, 0);
        chosen = 0xFFFF_FFFF;
    }
    if chosen != 0xFFFF_FFFF {
        let global_3 = read_f32(0x8042_CC88);
        let global_4 = read_f32(0x8042_CC8C);
        let global_5 = read_u32(0x8042_A050);
        let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(global_5, this as u32, chosen, field_0, global_3, global_4);
    }
    let field_18 = read_u32(arg4 + 0x18);
    if field_18 == 0 {
        call3(platform::rel(0x80AF_B560usize), this as u32, object_4 as u32, 0xFFFF_FFFF);
    } else {
        let field_4 = read_u32(arg5 + 4);
        call3(platform::rel(0x80AF_B670usize), this as u32, field_4, field_18);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_7DF8u32));
    }
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AFAB50` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80afab50() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFAB60` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_8006a4b0_80afab60(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let field_504 = u32::from(read_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize));
    if field_504 == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x6C) as usize;
        let result_2 = call1(method_3, object_4 as u32);
        let field_0_2 = u32::from(read_u8(result_2 as usize));
        write_u16((((this as u32).wrapping_add((field_0_2 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
        let field_ac = read_f32(object_4 + 0xAC);
        let field_ac_2 = read_f32(this + 0xAC);
        let chosen: f32;
        if field_ac > field_ac_2 {
            let global = read_f32(platform::rel(0x80B3_165Cusize));
            chosen = global;
        } else {
            let global_2 = read_f32(platform::rel(0x80B3_1660usize));
            chosen = global_2;
        }
        let object_60_3 = read_u32(object_4 + 0x60) as usize;
        let global_3 = read_f32(platform::rel(0x80B3_1664usize));
        let method_2 = read_u32(object_60_3 + 0x3FC) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(object_4 as u32, 1, 0, 0, global_3, chosen);
        let global_4 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global_4, 0x161, stack as u32, 0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFAFE0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn step_through_80afb000_80afafe0(this: usize) -> u32 {
    let field_534 = u32::from(read_u8(this + 0x534));
    if field_534 != 0 {
        let result = call1(platform::rel(0x80AF_B000usize), this as u32);
        return result;
    }
    let result_2 = call1(platform::rel(0x80AF_B1C0usize), this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFBCF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afbcf0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AFBE80` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80afbe80(this: usize) {
    let global = read_f32(platform::rel(0x80B3_163Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFBEA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afbea0() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AFBFB0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80afbfb0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_163Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u8(this + 0x390, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFBFD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afbfd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFBFE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afbfe0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFC100` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afc100() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x80AFC150` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_98_80afc150(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_163Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_1690usize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFC180` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afc180() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFC220` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afc220() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AFC230` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80afc230() -> u32 {
    0
}

/// Calls `0x80097B90`.
///
/// # Original (untabled)
/// - Address: `0x80AFC240` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_80097b90_80afc240(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(0x8009_7B90, arg3, field_4);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFC270` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_8016d4b0_80afc270(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x6D4) as u32) != 0 {
            write_u32(this + 0x6D4, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x6D4) as u32, 0x8032_9958);
            if ((this + 0x6D4) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x6D4) as u32, 0);
            }
        }
        if ((this + 0x59C) as u32) != 0 {
            if ((this + 0x59C) as u32) != 0 {
                write_u32(this + 0x59C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x59C) as u32, 0x8032_9958);
                if ((this + 0x59C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x59C) as u32, 0);
                }
            }
        }
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFC340` (`d_enemiesNP`), 1232 bytes.
pub unsafe fn step_through_8015f7c0_80afc340() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_166Cusize));
    let global_2 = read_u32(platform::rel(0x80B6_4F38usize));
    let global_3 = read_f32(platform::rel(0x80B3_170Cusize));
    let global_4 = read_f32(platform::rel(0x80B3_1710usize));
    let global_5 = read_f32(platform::rel(0x80B3_1714usize));
    let global_6 = read_f32(platform::rel(0x80B3_1718usize));
    let global_7 = read_f32(platform::rel(0x80B3_171Cusize));
    let global_8 = read_f32(platform::rel(0x80B3_1720usize));
    let global_9 = read_f32(platform::rel(0x80B3_1724usize));
    let global_10 = read_f32(platform::rel(0x80B3_165Cusize));
    let global_11 = read_f32(platform::rel(0x80B3_1728usize));
    let global_12 = read_f32(platform::rel(0x80B3_172Cusize));
    let global_13 = read_f32(platform::rel(0x80B3_1730usize));
    let global_14 = read_f32(platform::rel(0x80B3_1638usize));
    let global_15 = read_f32(platform::rel(0x80B3_1734usize));
    let global_16 = read_f32(platform::rel(0x80B3_1738usize));
    let global_17 = read_f32(platform::rel(0x80B3_173Cusize));
    let global_18 = read_f32(platform::rel(0x80B3_1740usize));
    let global_19 = read_f32(platform::rel(0x80B3_1664usize));
    let global_20 = read_u32(platform::rel(0x80B6_4F3Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_4F40usize));
    let global_22 = read_u32(platform::rel(0x80B6_4F44usize));
    let global_23 = read_u32(platform::rel(0x80B6_4F48usize));
    let global_24 = read_u32(platform::rel(0x80B6_4F4Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_4F50usize));
    let global_26 = read_u32(platform::rel(0x80B6_4F54usize));
    let global_27 = read_u32(platform::rel(0x80B6_4F58usize));
    write_f32(platform::rel(0x80B7_7D60usize), global);
    write_f32(platform::rel(0x80B7_7D64usize), global_3);
    write_f32(platform::rel(0x80B7_7D68usize), global_4);
    write_f32(platform::rel(0x80B7_7D6Cusize), global_5);
    write_f32(platform::rel(0x80B7_7D70usize), global_6);
    write_f32(platform::rel(0x80B7_7D74usize), global_7);
    write_f32(platform::rel(0x80B7_7D78usize), global_8);
    write_f32(platform::rel(0x80B7_7D7Cusize), global_9);
    write_f32(platform::rel(0x80B7_7D80usize), global_10);
    write_f32(platform::rel(0x80B7_7D84usize), global_11);
    write_f32(platform::rel(0x80B7_7D88usize), global_12);
    write_f32(platform::rel(0x80B7_7D8Cusize), global_13);
    write_f32(platform::rel(0x80B7_7D90usize), global_14);
    write_f32(platform::rel(0x80B7_7D94usize), global_15);
    write_f32(platform::rel(0x80B7_7D98usize), global_16);
    write_f32(platform::rel(0x80B7_7D9Cusize), global_17);
    write_f32(platform::rel(0x80B7_7DA0usize), global_18);
    write_f32(platform::rel(0x80B7_7DA4usize), global_19);
    write_u32(stack + 0x90, global_2);
    write_u32(stack + 0x94, global_20);
    write_u32(stack + 0x98, global_21);
    write_u32(stack + 0x9C, global_22);
    write_u32(stack + 0xA0, global_23);
    write_u32(stack + 0xA4, global_24);
    write_u32(stack + 0xA8, global_25);
    write_u32(stack + 0xAC, global_26);
    write_u32(stack + 0xB0, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_7DB8u32), platform::rel(0x80B6_4FECu32), platform::rel(0x80B6_4F50u32), global_26, global_25, global_24, global_23, global_22, global_18, global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_7DB8usize), platform::rel(0x80B6_5084u32));
    write_u32(platform::rel(0x80B7_7DC4usize), local_b0);
    write_u32(platform::rel(0x80B7_7DC8usize), local_b4);
    write_u32(platform::rel(0x80B7_7DCCusize), local_b8);
    write_u32(platform::rel(0x80B7_7DD0usize), local_a4);
    write_u32(platform::rel(0x80B7_7DD4usize), local_a8);
    write_u32(platform::rel(0x80B7_7DD8usize), local_ac);
    write_u32(platform::rel(0x80B7_7DDCusize), local_98);
    write_u32(platform::rel(0x80B7_7DE0usize), local_9c);
    write_u32(platform::rel(0x80B7_7DE4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7DB8u32), platform::rel(0x80AF_C810u32), platform::rel(0x80B7_7DA8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x80B6_4F5Cusize));
    let global_29 = read_u32(platform::rel(0x80B6_4F60usize));
    let global_30 = read_u32(platform::rel(0x80B6_4F64usize));
    let global_31 = read_u32(platform::rel(0x80B6_4F68usize));
    let global_32 = read_u32(platform::rel(0x80B6_4F6Cusize));
    let global_33 = read_u32(platform::rel(0x80B6_4F70usize));
    let global_34 = read_u32(platform::rel(0x80B6_4F74usize));
    let global_35 = read_u32(platform::rel(0x80B6_4F78usize));
    let global_36 = read_u32(platform::rel(0x80B6_4F7Cusize));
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
    method_call(platform::rel(0x80B7_7DF8u32), platform::rel(0x80B6_5008u32), platform::rel(0x80B6_4F74u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_7DF8usize), platform::rel(0x80B6_5084u32));
    write_u32(platform::rel(0x80B7_7E04usize), local_8c);
    write_u32(platform::rel(0x80B7_7E08usize), local_90);
    write_u32(platform::rel(0x80B7_7E0Cusize), local_94);
    write_u32(platform::rel(0x80B7_7E10usize), local_80);
    write_u32(platform::rel(0x80B7_7E14usize), local_84);
    write_u32(platform::rel(0x80B7_7E18usize), local_88);
    write_u32(platform::rel(0x80B7_7E1Cusize), local_74);
    write_u32(platform::rel(0x80B7_7E20usize), local_78);
    write_u32(platform::rel(0x80B7_7E24usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7DF8u32), platform::rel(0x80AF_C810u32), platform::rel(0x80B7_7DE8u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x80B6_4F80usize));
    let global_38 = read_u32(platform::rel(0x80B6_4F84usize));
    let global_39 = read_u32(platform::rel(0x80B6_4F88usize));
    let global_40 = read_u32(platform::rel(0x80B6_4F8Cusize));
    let global_41 = read_u32(platform::rel(0x80B6_4F90usize));
    let global_42 = read_u32(platform::rel(0x80B6_4F94usize));
    let global_43 = read_u32(platform::rel(0x80B6_4F98usize));
    let global_44 = read_u32(platform::rel(0x80B6_4F9Cusize));
    let global_45 = read_u32(platform::rel(0x80B6_4FA0usize));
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
    method_call(platform::rel(0x80B7_7E38u32), platform::rel(0x80B6_5024u32), platform::rel(0x80B6_4F98u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7E38usize), platform::rel(0x80B6_5084u32));
    write_u32(platform::rel(0x80B7_7E44usize), local_68);
    write_u32(platform::rel(0x80B7_7E48usize), local_6c);
    write_u32(platform::rel(0x80B7_7E4Cusize), local_70);
    write_u32(platform::rel(0x80B7_7E50usize), local_5c);
    write_u32(platform::rel(0x80B7_7E54usize), local_60);
    write_u32(platform::rel(0x80B7_7E58usize), local_64);
    write_u32(platform::rel(0x80B7_7E5Cusize), local_50);
    write_u32(platform::rel(0x80B7_7E60usize), local_54);
    write_u32(platform::rel(0x80B7_7E64usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7E38u32), platform::rel(0x80AF_C810u32), platform::rel(0x80B7_7E28u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x80B6_4FA4usize));
    let global_47 = read_u32(platform::rel(0x80B6_4FA8usize));
    let global_48 = read_u32(platform::rel(0x80B6_4FACusize));
    let global_49 = read_u32(platform::rel(0x80B6_4FB0usize));
    let global_50 = read_u32(platform::rel(0x80B6_4FB4usize));
    let global_51 = read_u32(platform::rel(0x80B6_4FB8usize));
    let global_52 = read_u32(platform::rel(0x80B6_4FBCusize));
    let global_53 = read_u32(platform::rel(0x80B6_4FC0usize));
    let global_54 = read_u32(platform::rel(0x80B6_4FC4usize));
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
    method_call(platform::rel(0x80B7_7E78u32), platform::rel(0x80B6_5040u32), platform::rel(0x80B6_4FBCu32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7E78usize), platform::rel(0x80B6_5084u32));
    write_u32(platform::rel(0x80B7_7E84usize), local_44);
    write_u32(platform::rel(0x80B7_7E88usize), local_48);
    write_u32(platform::rel(0x80B7_7E8Cusize), local_4c);
    write_u32(platform::rel(0x80B7_7E90usize), local_38);
    write_u32(platform::rel(0x80B7_7E94usize), local_3c);
    write_u32(platform::rel(0x80B7_7E98usize), local_40);
    write_u32(platform::rel(0x80B7_7E9Cusize), local_2c);
    write_u32(platform::rel(0x80B7_7EA0usize), local_30);
    write_u32(platform::rel(0x80B7_7EA4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7E78u32), platform::rel(0x80AF_C810u32), platform::rel(0x80B7_7E68u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x80B6_4FC8usize));
    let global_56 = read_u32(platform::rel(0x80B6_4FCCusize));
    let global_57 = read_u32(platform::rel(0x80B6_4FD0usize));
    let global_58 = read_u32(platform::rel(0x80B6_4FD4usize));
    let global_59 = read_u32(platform::rel(0x80B6_4FD8usize));
    let global_60 = read_u32(platform::rel(0x80B6_4FDCusize));
    let global_61 = read_u32(platform::rel(0x80B6_4FE0usize));
    let global_62 = read_u32(platform::rel(0x80B6_4FE4usize));
    let global_63 = read_u32(platform::rel(0x80B6_4FE8usize));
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
    method_call(platform::rel(0x80B7_7EB8u32), platform::rel(0x80B6_5064u32), platform::rel(0x80B6_4FE0u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7EB8usize), platform::rel(0x80B6_5084u32));
    write_u32(platform::rel(0x80B7_7EC4usize), local_20);
    write_u32(platform::rel(0x80B7_7EC8usize), local_24);
    write_u32(platform::rel(0x80B7_7ECCusize), local_28);
    write_u32(platform::rel(0x80B7_7ED0usize), local_14);
    write_u32(platform::rel(0x80B7_7ED4usize), local_18);
    write_u32(platform::rel(0x80B7_7ED8usize), local_1c);
    write_u32(platform::rel(0x80B7_7EDCusize), global_55);
    write_u32(platform::rel(0x80B7_7EE0usize), local_c);
    write_u32(platform::rel(0x80B7_7EE4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B7_7EB8u32), platform::rel(0x80AF_C810u32), platform::rel(0x80B7_7EA8u32), local_c, global_55, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFC870` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80afc870(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AFC900` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80afc900(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFCA30` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80afcb50_80afca30(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x604, field_4 & 0xF);
    write_u32(this + 0x608, field_4 & 0xF);
    write_u8(this + 0x348, ((field_4 >> 4) & 1) as u8);
    call2(platform::rel(0x80AF_CB50usize), this as u32, field_4 & 0xF);
    let field_604 = read_u32(this + 0x604);
    let global = read_f32(platform::rel(0x80B3_17A4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u8(this + 0x36D, 2);
    if field_604 == 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_7f4ce8b0 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_1750u32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4ce8b0 as u16);
    } else {
        let field_604_2 = read_u32(this + 0x604);
        let field_348_2 = u32::from(read_u8(this + 0x348));
        let field_0 = read_u16(((field_348_2 << 1).wrapping_add((field_604_2.wrapping_sub(1).rotate_left(2) & 0xC).wrapping_add(platform::rel(0x80B3_1758u32)))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_0 as u16);
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x5CC, field_102 as u16);
    write_u16(this + 0x5CA, 0);
    let result_2 = call1(0x8016_2590, this as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, result_2, platform::rel(0x80B3_1780u32));
    let field_604_3 = read_u32(this + 0x604);
    write_u32(this + 0x160, field_604_3);
    call1(0x8008_C330, (this + 0x148) as u32);
    call4(0x800B_86F0, (this + 0x484) as u32, 0, 8, 4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_7F88u32));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AFCCF0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_14_80afccf0(this: usize) -> u32 {
    let field_5c4 = read_u32(this + 0x5C4);
    let object_544 = read_u32((((this as u32).wrapping_add(field_5c4 << 6)).wrapping_add(0x544)) as usize) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, ((this as u32).wrapping_add(field_5c4 << 6)).wrapping_add(0x544));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFCD30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afcd30() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFCD40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80afcd40() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFCD50` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80afd720_80afcd50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_7FC8u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        call1(platform::rel(0x80AF_D720usize), this as u32);
    }
    let result_4 = call1(platform::rel(0x80AF_CED0usize), this as u32);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFD350` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b8700_80afd350(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_17D8usize));
    let global_2 = read_f32(platform::rel(0x80B3_17D4usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_604 = read_u32(this + 0x604);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    if field_604 == 0 {
        let global_3 = read_f32(platform::rel(0x80B3_17DCusize));
        let global_4 = read_f32(platform::rel(0x80B3_17E0usize));
        let global_5 = read_f32(platform::rel(0x80B3_17E4usize));
        write_f32(stack + 0xC, field_ac);
        write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_3)));
        write_f32(stack + 0x14, field_b4);
        write_f32(stack, global_4);
        write_f32(stack + 4, global_5);
        write_f32(stack + 8, global_4);
    }
    write_u32(stack + 0x1C, 0);
    let local_14 = read_f32(stack + 0xC);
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
    let global_6 = read_f32(platform::rel(0x80B3_17A8usize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack + 0x28, local_8);
    write_f32(stack + 0x2C, local_c);
    write_f32(stack + 0x30, local_10);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_1750u32), local_1c, local_18, local_14, local_10, local_c, local_8);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AFD4B0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_slot_d4_80afd4b0(this: usize) -> u32 {
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    if (field_102 as i32) >= 0 {
        write_u8(this + 0x348, 0);
    } else {
        write_u8(this + 0x348, 1);
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x459, field_348 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_8108u32));
    result
}

/// Calls `0x80097C40`.
///
/// # Original (untabled)
/// - Address: `0x80AFD4F0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_80097c40_80afd4f0(this: usize) -> u32 {
    write_u32(this + 0x5D0, 0);
    let result = call1(0x8009_7C40, this as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFD5F0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80065ac0_80afd5f0(this: usize, arg4: u32) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_7FC8u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let result_3 = call2(0x8006_5AC0, this as u32, arg4);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AFD8E0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80afd8e0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_17A8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFD900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afd900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDAA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdaa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDAB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdab0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDCE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDD30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdd30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDD40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdd40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDF00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdf00() {
}

/// Calls `0x800A1830`.
///
/// # Original (untabled)
/// - Address: `0x80AFDF10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1830_80afdf10(arg3: u32) -> u32 {
    let result = call1(0x800A_1830, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFDFA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afdfa0() {
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80AFE0B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7e90_80afe0b0(arg3: u32) -> u32 {
    let result = call1(0x800A_7E90, arg3);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80AFE0C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80afe0c0(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFE0D0` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_800b8ee0_80afe0d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_8EE0, (this + 0x484) as u32);
    let chosen: u32;
    if result == 3 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x234) as usize;
        call1(method, this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x238) as usize;
        let result_3 = call1(method_2, this as u32);
        chosen = result_3;
    } else {
        let chosen_2: u32;
        if result == 0 {
            let field_49c = read_u32(this + 0x49C);
            let chosen_3: u32;
            if field_49c != 0 {
                call1(0x800B_8BB0, (this + 0x484) as u32);
                let global = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                let result_6 = call4(0x8019_8C30, global, 0x26C, stack as u32, 0);
                if field_49c == 1 {
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60_3 + 0x148) as usize;
                    let result_7 = call1(method_3, this as u32);
                    return result_7;
                }
                if field_49c == 3 {
                    let object_60_4 = read_u32(this + 0x60) as usize;
                    let method_4 = read_u32(object_60_4 + 0x14C) as usize;
                    let result_8 = call1(method_4, this as u32);
                    return result_8;
                }
                chosen_3 = result_6;
            } else {
                chosen_3 = result;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFE2B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80afe2b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFE340` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_802dca98_80afe340(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x544), 0x8016_9D20, 0x40, 2);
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
/// - Address: `0x80AFECF0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80afedd0_80afecf0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80AF_EDD0usize), field_30);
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
/// - Address: `0x80AFEF40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80afef40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFF040` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80aff0d0_80aff040(this: usize) -> u32 {
    call1(platform::rel(0x80AF_F0D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_18B4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u8(this + 0x36D, 2);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_1890u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_8198u32));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80AFF190` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_10_80aff190(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFF2C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aff2c0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFF2D0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_80aff2d0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFF320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aff320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFF330` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aff330() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFF340` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aff340() {
}

/// Calls `0x80097C40`.
///
/// # Original (untabled)
/// - Address: `0x80AFF350` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80097c40_80aff350(arg3: u32) -> u32 {
    let result = call1(0x8009_7C40, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFF360` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_80aff360(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80AFF3E0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80aff3e0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_5918usize));
    let global_2 = read_u32(platform::rel(0x80B6_5924usize));
    let global_3 = read_u32(platform::rel(0x80B6_591Cusize));
    let global_4 = read_u32(platform::rel(0x80B6_5920usize));
    let global_5 = read_u32(platform::rel(0x80B6_5928usize));
    let global_6 = read_u32(platform::rel(0x80B6_592Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_5930usize));
    let global_8 = read_u32(platform::rel(0x80B6_5934usize));
    let global_9 = read_u32(platform::rel(0x80B6_5938usize));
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
    method_call(platform::rel(0x80B7_8198u32), platform::rel(0x80B6_593Cu32), platform::rel(0x80B6_5930u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8198usize), platform::rel(0x80B6_595Cu32));
    write_u32(platform::rel(0x80B7_81A4usize), local_20);
    write_u32(platform::rel(0x80B7_81A8usize), local_24);
    write_u32(platform::rel(0x80B7_81ACusize), local_28);
    write_u32(platform::rel(0x80B7_81B0usize), local_14);
    write_u32(platform::rel(0x80B7_81B4usize), local_18);
    write_u32(platform::rel(0x80B7_81B8usize), local_1c);
    write_u32(platform::rel(0x80B7_81BCusize), local_8);
    write_u32(platform::rel(0x80B7_81C0usize), local_c);
    write_u32(platform::rel(0x80B7_81C4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_8198u32), platform::rel(0x80AF_F4F0u32), platform::rel(0x80B7_8188u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFF550` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80aff550(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AFF5E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80aff5e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80AFF6C0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80aff6c0(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFF6F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aff6f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFF700` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aff700() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AFF710` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aff710() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AFF720` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80aff720() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AFF730` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80aff730(arg3: u32, arg4: u32) {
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
/// - Address: `0x80AFF790` (`d_enemiesNP`), 700 bytes.
pub unsafe fn create_80aff790() -> u32 {
    let result = call1(0x8016_28C0, 0x10C0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_5CE0u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B6_5CE0u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_8D10, result.wrapping_add(0x588));
        write_u32(result.wrapping_add(0x588) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x608) as usize, 0);
        write_u32(result.wrapping_add(0x60C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        write_u32(result.wrapping_add(0x614) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x618));
        write_u32(result.wrapping_add(0x60C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x634) as usize, 0);
        let global = read_f32(platform::rel(0x80B3_18B8usize));
        write_u32(result.wrapping_add(0x638) as usize, 0);
        write_f32(result.wrapping_add(0x644) as usize, global);
        write_f32(result.wrapping_add(0x648) as usize, global);
        write_f32(result.wrapping_add(0x64C) as usize, global);
        write_u32(result.wrapping_add(0x640) as usize, platform::rel(0x80B6_5FD0u32));
        call2(0x802D_7AA0, result.wrapping_add(0x650), platform::rel(0x80B6_5FD0u32));
        write_u32(result.wrapping_add(0x650) as usize, platform::rel(0x80B4_C310u32));
        let global_2 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0x768) as usize, global_2);
        write_f32(result.wrapping_add(0x76C) as usize, global_2);
        write_f32(result.wrapping_add(0x770) as usize, global_2);
        write_u32(result.wrapping_add(0x764) as usize, platform::rel(0x80B6_5FC0u32));
        call2(0x802D_7AA0, result.wrapping_add(0x774), platform::rel(0x80B6_5FC0u32));
        write_u32(result.wrapping_add(0x774) as usize, 0x8032_9958);
        let global_3 = read_f32(platform::rel(0x80B3_18B8usize));
        write_u32(result.wrapping_add(0x888) as usize, 0);
        write_u32(result.wrapping_add(0x88C) as usize, 0);
        write_u8(result.wrapping_add(0x890) as usize, 0);
        write_u8(result.wrapping_add(0x891) as usize, 0);
        write_u32(result.wrapping_add(0x894) as usize, 0);
        write_u32(result.wrapping_add(0x898) as usize, 0);
        write_f32(result.wrapping_add(0x8A0) as usize, global_3);
        write_f32(result.wrapping_add(0x8A4) as usize, global_3);
        write_f32(result.wrapping_add(0x8A8) as usize, global_3);
        write_u32(result.wrapping_add(0x89C) as usize, platform::rel(0x80B6_5FB0u32));
        call2(0x802D_7AA0, result.wrapping_add(0x8AC), platform::rel(0x80B6_5FB0u32));
        write_u32(result.wrapping_add(0x8AC) as usize, platform::rel(0x80B4_C310u32));
        let global_4 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0x9C4) as usize, global_4);
        write_f32(result.wrapping_add(0x9C8) as usize, global_4);
        write_f32(result.wrapping_add(0x9CC) as usize, global_4);
        write_u32(result.wrapping_add(0x9C0) as usize, platform::rel(0x80B6_5FA0u32));
        call2(0x802D_7AA0, result.wrapping_add(0x9D0), platform::rel(0x80B6_5FA0u32));
        write_u32(result.wrapping_add(0x9D0) as usize, platform::rel(0x80B4_C310u32));
        let global_5 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0xAE8) as usize, global_5);
        write_f32(result.wrapping_add(0xAEC) as usize, global_5);
        write_f32(result.wrapping_add(0xAF0) as usize, global_5);
        write_u32(result.wrapping_add(0xAE4) as usize, platform::rel(0x80B6_5F90u32));
        call2(0x802D_7AA0, result.wrapping_add(0xAF4), platform::rel(0x80B6_5F90u32));
        write_u32(result.wrapping_add(0xAF4) as usize, platform::rel(0x80B4_C310u32));
        let global_6 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0xC0C) as usize, global_6);
        write_f32(result.wrapping_add(0xC10) as usize, global_6);
        write_f32(result.wrapping_add(0xC14) as usize, global_6);
        write_u32(result.wrapping_add(0xC08) as usize, platform::rel(0x80B6_5F80u32));
        call2(0x802D_7AA0, result.wrapping_add(0xC18), platform::rel(0x80B6_5F80u32));
        write_u32(result.wrapping_add(0xC18) as usize, platform::rel(0x80B4_C310u32));
        let global_7 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0xD30) as usize, global_7);
        write_f32(result.wrapping_add(0xD34) as usize, global_7);
        write_f32(result.wrapping_add(0xD38) as usize, global_7);
        write_u32(result.wrapping_add(0xD2C) as usize, platform::rel(0x80B6_5F70u32));
        call2(0x802D_7AA0, result.wrapping_add(0xD3C), platform::rel(0x80B6_5F70u32));
        write_u32(result.wrapping_add(0xD3C) as usize, platform::rel(0x80B4_C310u32));
        let global_8 = read_f32(platform::rel(0x80B3_18B8usize));
        write_f32(result.wrapping_add(0xE54) as usize, global_8);
        write_f32(result.wrapping_add(0xE58) as usize, global_8);
        write_f32(result.wrapping_add(0xE5C) as usize, global_8);
        write_u32(result.wrapping_add(0xE50) as usize, platform::rel(0x80B6_5F60u32));
        write_u32(result.wrapping_add(0xE80) as usize, result);
        write_u32(result.wrapping_add(0xE60) as usize, result.wrapping_add(0x640));
        write_u32(result.wrapping_add(0xE64) as usize, result.wrapping_add(0x764));
        write_u32(result.wrapping_add(0xE68) as usize, result.wrapping_add(0x89C));
        write_u32(result.wrapping_add(0xE6C) as usize, result.wrapping_add(0x9C0));
        write_u32(result.wrapping_add(0xE70) as usize, result.wrapping_add(0xAE4));
        write_u32(result.wrapping_add(0xE74) as usize, result.wrapping_add(0xC08));
        write_u32(result.wrapping_add(0xE78) as usize, result.wrapping_add(0xD2C));
        write_u32(result.wrapping_add(0xE7C) as usize, result.wrapping_add(0xE50));
        let method_call = platform::guest_fn!(0x8007_F7A0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
        method_call(result.wrapping_add(0xEA8), result.wrapping_add(0xC08), result.wrapping_add(0xAE4), result.wrapping_add(0x9C0), result.wrapping_add(0x89C), result.wrapping_add(0x764), result.wrapping_add(0x640), platform::rel(0x80B6_5F60u32));
        call1(0x802D_7AA0, result.wrapping_add(0xF8C));
        write_u32(result.wrapping_add(0xF8C) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x10A0) as usize, 0);
        write_u32(result.wrapping_add(0x10A4) as usize, 0);
        write_u8(result.wrapping_add(0x10A8) as usize, 0);
        write_u8(result.wrapping_add(0x10A9) as usize, 0);
        write_u32(result.wrapping_add(0x10AC) as usize, 0);
        write_u32(result.wrapping_add(0x10B0) as usize, 0);
    }
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B01600` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_80064f50_80b01600(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(platform::rel(0x80B0_0EA0usize), this as u32);
        call2(platform::rel(0x80B0_0EF0usize), stack as u32, this as u32);
        call2(platform::rel(0x80AF_FC90usize), (this + 0x5C4) as u32, stack as u32);
        call1(platform::rel(0x80B0_0460usize), this as u32);
        let field_10b7 = u32::from(read_u8(this + 0x10B7));
        if field_10b7 != 0 {
            call1(platform::rel(0x80B0_12E0usize), this as u32);
        }
        call1(platform::rel(0x80B0_0A50usize), this as u32);
        call1(0x8007_FDA0, (this + 0xEA8) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B016B0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80afffb0_80b016b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_8200u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method_2 = read_u32(object_548 + 0x14) as usize;
        call1(method_2, (this + 0x548) as u32);
    }
    call1(platform::rel(0x80AF_FFB0usize), (this + 0x5C4) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B01740` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80b00b90_80b01740(this: usize) -> u32 {
    call1(platform::rel(0x80B0_0B90usize), this as u32);
    call1(0x800B_81B0, (this + 0x638) as u32);
    call1(0x8007_F950, (this + 0xEA8) as u32);
    let field_10b6 = u32::from(read_u8(this + 0x10B6));
    if field_10b6 != 0 {
        let pointer = read_u32(0x8042_9F10) as usize;
        let field_170 = u32::from(read_u8(pointer + 0x170));
        write_u8(pointer + 0x170, field_170.wrapping_sub(1) as u8);
    }
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B01A20` (`d_enemiesNP`), 328 bytes.
pub unsafe fn step_through_800964a0_80b01a20(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(arg5 + 4);
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result == 0 {
        let result_2 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
        chosen = result_2;
    } else {
        if result != 1 {
            if result != 3 {
                return result;
            }
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x208) as usize;
        call2(method_2, this as u32, field_4.wrapping_add(0xAC));
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_4 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_4 as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_5 = call2(method_3, result_4, platform::rel(0x80B7_8280u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            let global = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
            call4(0x8019_7F00, global, 0x1F5, (stack + 8) as u32, 0);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_4, this as u32, platform::rel(0x80B7_82C0u32));
            chosen_2 = result_8;
        } else {
            let field_ec = read_f32(this + 0xEC);
            let field_e8 = read_f32(this + 0xE8);
            write_f32(stack, field_e8);
            write_f32(stack + 4, field_ec);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
            let result_9 = method_call(this as u32, field_4, stack as u32, 0x8035_7BB4, 1, field_e8);
            chosen_2 = result_9;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B01B70` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_8007f950_80b01b70(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_8340u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_5 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_5, result_3, platform::rel(0x80B7_8380u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_4 = read_u32(arg5 + 4) as usize;
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x3F4) as usize;
            call3(method, object_4 as u32, this as u32, 3);
            write_u32(object_4 + 0x1078, 0xF);
            return 1;
        }
    }
    let object_4_2 = read_u32(arg5 + 4) as usize;
    let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
    let method_6 = read_u32(object_60_2 + 0x3D4) as usize;
    let result_6 = call1(method_6, object_4_2 as u32);
    if result_6 == 0 {
        call1(0x8007_F950, (this + 0xEA8) as u32);
        let result_8 = call3(0x8009_FCC0, this as u32, arg4, arg5 as u32);
        return result_8;
    }
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B01C90` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_8008c3e0_80b01c90(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    write_u8(this + 0x38D, field_0 as u8);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B6_5C84u32));
    call1(platform::rel(0x80B0_0F20usize), this as u32);
    call1(0x8007_F900, (this + 0xEA8) as u32);
    write_u8(this + 0x10B8, 0);
    call1(platform::rel(0x80B0_0050usize), (this + 0x5C4) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result_6 = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result_6 as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_7 = call2(method_4, result_6, platform::rel(0x80B7_8280u32));
    if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B7_8380u32));
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_3 + 0xD4) as usize;
        call2(method_5, this as u32, platform::rel(0x80B7_8340u32));
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B01D90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b01d90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B01DA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b01da0() {
}

/// Stores to `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80B01F10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_b4_80b01f10(this: usize) {
    let global = read_f32(platform::rel(0x80B3_19FCusize));
    write_f32(this + 0xB4, global);
}

/// Stores 2 fields, starting at `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x80B02020` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_114_80b02020(this: usize) {
    let global = read_f32(platform::rel(0x80B3_1A04usize));
    write_f32(this + 0x114, global);
    write_u8(this + 0x10B7, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B02420` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b02420() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B02610` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80b02610() {
}

/// Calls `0x80B010F0`.
///
/// # Original (untabled)
/// - Address: `0x80B02620` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b010f0_80b02620(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B0_10F0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B026B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b026b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B02850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b02850() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B029E0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80b003c0_80b029e0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_1928usize));
    let global_2 = read_f32(platform::rel(0x80B3_1924usize));
    let method_call = platform::guest_fn!(platform::rel(0x80B0_03C0usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(arg3, 3, 0, global, global_2);
    call1(platform::rel(0x80B0_0070usize), arg3.wrapping_add(0x5C4));
    call1(0x8007_F950, arg3.wrapping_add(0xEA8));
    call1(0x800A_1470, arg3);
    let result_5 = call1(platform::rel(0x80B0_0B10usize), arg3);
    result_5
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80B02A50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80b02a50(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B02A60` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80b02a60(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B02AB0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80b003c0_80b02ab0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_1928usize));
    let global_2 = read_f32(platform::rel(0x80B3_1924usize));
    let method_call = platform::guest_fn!(platform::rel(0x80B0_03C0usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(arg3, 3, 0, global, global_2);
    call1(platform::rel(0x80B0_0070usize), arg3.wrapping_add(0x5C4));
    call1(0x8007_F950, arg3.wrapping_add(0xEA8));
    call1(0x800A_16A0, arg3);
    let result_5 = call1(platform::rel(0x80B0_0B10usize), arg3);
    result_5
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80B02B20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80b02b20(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B02B30` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80b02b30(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x80B02B80` (`d_enemiesNP`), 32 bytes.
pub unsafe fn forward_to_8016c890_80b02b80(arg3: u32, arg4: u32) -> u32 {
    let result = call5(0x8016_C890, platform::rel(0x80B6_63B0u32), 0, arg4, 0, arg3.wrapping_add(4));
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B02BA0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b02ba0() -> u32 {
    0
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02BB0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02bb0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_63C8u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02BE0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02be0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02C00` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02c00(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_63D8u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02C30` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02c30(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02C50` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02c50(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_63ECu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02C80` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02c80(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02CA0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02ca0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_63FCu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02CD0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02cd0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02CF0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02cf0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_640Cu32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02D20` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02d20(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80B02D40` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80b02d40(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02D50` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_slot_a0_80b02d50(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    call6(method, (this + 0x10) as u32, platform::rel(0x80B6_641Cu32), 0, arg4, 0, (this + 4) as u32);
    1
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80B02DA0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_a0_80b02da0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xA0) as usize;
    let result = call6(method, (this + 0x10) as u32, platform::rel(0x80B6_6430u32), 0, arg4, 0, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80B02DD0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_b0_80b02dd0(this: usize, arg4: u32) -> u32 {
    let object_10 = read_u32(this + 0x10) as usize;
    let method = read_u32(object_10 + 0xB0) as usize;
    let result = call4(method, (this + 0x10) as u32, arg4, 0, (this + 4) as u32);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B02DF0` (`d_enemiesNP`), 456 bytes.
pub unsafe fn step_through_8016d4b0_80b02df0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xF8C) as u32) != 0 {
            write_u32(this + 0xF8C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0xF8C) as u32, 0x8032_9958);
            if ((this + 0xF8C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0xF8C) as u32, 0);
            }
        }
        call2(0x8007_F810, (this + 0xEA8) as u32, 0xFFFF_FFFF);
        if ((this + 0x5C4) as u32) != 0 {
            if ((this + 0x638) as u32) != 0 {
                if ((this + 0xD2C) as u32) != 0 {
                    if ((this + 0xD3C) as u32) != 0 {
                        if ((this + 0xD3C) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0xD3C) as u32, 0);
                        }
                    }
                }
                if ((this + 0xC08) as u32) != 0 {
                    if ((this + 0xC18) as u32) != 0 {
                        if ((this + 0xC18) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0xC18) as u32, 0);
                        }
                    }
                }
                if ((this + 0xAE4) as u32) != 0 {
                    if ((this + 0xAF4) as u32) != 0 {
                        if ((this + 0xAF4) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0xAF4) as u32, 0);
                        }
                    }
                }
                if ((this + 0x9C0) as u32) != 0 {
                    if ((this + 0x9D0) as u32) != 0 {
                        if ((this + 0x9D0) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0x9D0) as u32, 0);
                        }
                    }
                }
                if ((this + 0x89C) as u32) != 0 {
                    if ((this + 0x8AC) as u32) != 0 {
                        if ((this + 0x8AC) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0x8AC) as u32, 0);
                        }
                    }
                }
                if ((this + 0x764) as u32) != 0 {
                    if ((this + 0x774) as u32) != 0 {
                        write_u32(this + 0x774, 0x8032_9958);
                        call2(0x8016_D4B0, (this + 0x774) as u32, 0x8032_9958);
                        if ((this + 0x774) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0x774) as u32, 0);
                        }
                    }
                }
                if ((this + 0x640) as u32) != 0 {
                    if ((this + 0x650) as u32) != 0 {
                        if ((this + 0x650) as u32) != 0 {
                            call2(0x802D_7B20, (this + 0x650) as u32, 0);
                        }
                    }
                }
            }
            call2(0x8016_76A0, (this + 0x60C) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x5C8) as u32, 0xFFFF_FFFF);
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

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B02FC0` (`d_enemiesNP`), 1972 bytes.
pub unsafe fn step_through_8015f7c0_80b02fc0() -> u32 {
    // The original's frame of 0x170 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 90]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_1A18usize));
    let global_2 = read_f32(platform::rel(0x80B3_1A20usize));
    let global_3 = read_f32(platform::rel(0x80B3_1A1Cusize));
    write_f32(platform::rel(0x80B7_81C8usize), global);
    let pointer = read_u32(platform::rel(0x80B3_18BCusize)) as usize;
    write_f32(platform::rel(0x80B7_81CCusize), global_3);
    let global_4 = read_u32(platform::rel(0x80B6_60C0usize));
    write_f32(platform::rel(0x80B7_81D0usize), global);
    let global_5 = read_f32(platform::rel(0x80B3_19E4usize));
    write_f32(platform::rel(0x80B7_81D4usize), (f64::from(global) * f64::from(global_2)) as f32);
    let global_6 = read_f32(platform::rel(0x80B3_1A24usize));
    write_f32(platform::rel(0x80B7_81D8usize), (f64::from(global_3) * f64::from(global_2)) as f32);
    let global_7 = read_u32(platform::rel(0x80B6_60C4usize));
    write_f32(platform::rel(0x80B7_81DCusize), (f64::from(global) * f64::from(global_2)) as f32);
    let global_8 = read_u32(platform::rel(0x80B6_60C8usize));
    let field_4 = read_f32(pointer + 4);
    let field_0 = read_f32(pointer);
    let field_8 = read_f32(pointer + 8);
    let global_9 = read_u32(platform::rel(0x80B6_60CCusize));
    let global_10 = read_u32(platform::rel(0x80B6_60D0usize));
    let global_11 = read_u32(platform::rel(0x80B6_60D4usize));
    let global_12 = read_f32(platform::rel(0x80B3_19E0usize));
    let global_13 = read_f32(platform::rel(0x80B3_1A28usize));
    let global_14 = read_u32(platform::rel(0x80B6_60D8usize));
    let global_15 = read_u32(platform::rel(0x80B6_60DCusize));
    let global_16 = read_u32(platform::rel(0x80B6_60E0usize));
    write_f32(platform::rel(0x80B7_81E0usize), (f64::from(field_0) * f64::from(global)) as f32);
    write_f32(platform::rel(0x80B7_81E4usize), (f64::from(field_4) * f64::from(global_3)) as f32);
    write_f32(platform::rel(0x80B7_81E8usize), (f64::from(field_8) * f64::from(global)) as f32);
    write_f32(platform::rel(0x80B7_81ECusize), (f64::from((f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32) / f64::from(global_6)) as f32);
    write_f32(platform::rel(0x80B6_5C88usize), fadds(f64::from(global_12), f64::from((f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32)));
    write_f32(platform::rel(0x80B6_5C8Cusize), fadds(f64::from(global_13), f64::from((f64::from(global_5) * f64::from((f64::from(field_0) * f64::from(global)) as f32)) as f32)));
    write_f32(platform::rel(0x80B6_5C90usize), fadds(f64::from(global_13), f64::from((f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32)));
    write_u32(stack + 0x120, global_4);
    write_u32(stack + 0x124, global_7);
    write_u32(stack + 0x128, global_8);
    write_u32(stack + 0x12C, global_9);
    write_u32(stack + 0x130, global_10);
    write_u32(stack + 0x134, global_11);
    write_u32(stack + 0x138, global_14);
    write_u32(stack + 0x13C, global_15);
    write_u32(stack + 0x140, global_16);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_8200u32), platform::rel(0x80B6_6204u32), platform::rel(0x80B6_60D8u32), global_15, global_14, global_11, global_10, global_9, fadds(f64::from(global_13), f64::from((f64::from(global_5) * f64::from((f64::from(field_0) * f64::from(global)) as f32)) as f32)), fadds(f64::from(global_12), f64::from((f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32)), (f64::from((f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32) / f64::from(global_6)) as f32, (f64::from(global_5) * f64::from((f64::from(field_4) * f64::from(global_3)) as f32)) as f32, (f64::from(field_8) * f64::from(global)) as f32, (f64::from(field_0) * f64::from(global)) as f32, (f64::from(field_4) * f64::from(global_3)) as f32);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B7_8200usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_820Cusize), local_140);
    write_u32(platform::rel(0x80B7_8210usize), local_144);
    write_u32(platform::rel(0x80B7_8214usize), local_148);
    write_u32(platform::rel(0x80B7_8218usize), local_134);
    write_u32(platform::rel(0x80B7_821Cusize), local_138);
    write_u32(platform::rel(0x80B7_8220usize), local_13c);
    write_u32(platform::rel(0x80B7_8224usize), local_128);
    write_u32(platform::rel(0x80B7_8228usize), local_12c);
    write_u32(platform::rel(0x80B7_822Cusize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8200u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_81F0u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_17 = read_u32(platform::rel(0x80B6_60E4usize));
    let global_18 = read_u32(platform::rel(0x80B6_60E8usize));
    let global_19 = read_u32(platform::rel(0x80B6_60ECusize));
    let global_20 = read_u32(platform::rel(0x80B6_60F0usize));
    let global_21 = read_u32(platform::rel(0x80B6_60F4usize));
    let global_22 = read_u32(platform::rel(0x80B6_60F8usize));
    let global_23 = read_u32(platform::rel(0x80B6_60FCusize));
    let global_24 = read_u32(platform::rel(0x80B6_6100usize));
    let global_25 = read_u32(platform::rel(0x80B6_6104usize));
    write_u32(stack + 0xFC, global_17);
    write_u32(stack + 0x100, global_18);
    write_u32(stack + 0x104, global_19);
    write_u32(stack + 0x108, global_20);
    write_u32(stack + 0x10C, global_21);
    write_u32(stack + 0x110, global_22);
    write_u32(stack + 0x114, global_23);
    write_u32(stack + 0x118, global_24);
    write_u32(stack + 0x11C, global_25);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8240u32), platform::rel(0x80B6_6228u32), platform::rel(0x80B6_60FCu32), global_24, global_23, global_22, global_21, global_20);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_8240usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_824Cusize), local_11c);
    write_u32(platform::rel(0x80B7_8250usize), local_120);
    write_u32(platform::rel(0x80B7_8254usize), local_124);
    write_u32(platform::rel(0x80B7_8258usize), local_110);
    write_u32(platform::rel(0x80B7_825Cusize), local_114);
    write_u32(platform::rel(0x80B7_8260usize), local_118);
    write_u32(platform::rel(0x80B7_8264usize), local_104);
    write_u32(platform::rel(0x80B7_8268usize), local_108);
    write_u32(platform::rel(0x80B7_826Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8240u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_8230u32), local_108, local_104, local_118, local_114, local_110);
    let global_26 = read_u32(platform::rel(0x80B6_6108usize));
    let global_27 = read_u32(platform::rel(0x80B6_610Cusize));
    let global_28 = read_u32(platform::rel(0x80B6_6110usize));
    let global_29 = read_u32(platform::rel(0x80B6_6114usize));
    let global_30 = read_u32(platform::rel(0x80B6_6118usize));
    let global_31 = read_u32(platform::rel(0x80B6_611Cusize));
    let global_32 = read_u32(platform::rel(0x80B6_6120usize));
    let global_33 = read_u32(platform::rel(0x80B6_6124usize));
    let global_34 = read_u32(platform::rel(0x80B6_6128usize));
    write_u32(stack + 0xD8, global_26);
    write_u32(stack + 0xDC, global_27);
    write_u32(stack + 0xE0, global_28);
    write_u32(stack + 0xE4, global_29);
    write_u32(stack + 0xE8, global_30);
    write_u32(stack + 0xEC, global_31);
    write_u32(stack + 0xF0, global_32);
    write_u32(stack + 0xF4, global_33);
    write_u32(stack + 0xF8, global_34);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8280u32), platform::rel(0x80B6_624Cu32), platform::rel(0x80B6_6120u32), global_33, global_32, global_31, global_30, global_29);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_8280usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_828Cusize), local_f8);
    write_u32(platform::rel(0x80B7_8290usize), local_fc);
    write_u32(platform::rel(0x80B7_8294usize), local_100);
    write_u32(platform::rel(0x80B7_8298usize), local_ec);
    write_u32(platform::rel(0x80B7_829Cusize), local_f0);
    write_u32(platform::rel(0x80B7_82A0usize), local_f4);
    write_u32(platform::rel(0x80B7_82A4usize), local_e0);
    write_u32(platform::rel(0x80B7_82A8usize), local_e4);
    write_u32(platform::rel(0x80B7_82ACusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8280u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_8270u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_35 = read_u32(platform::rel(0x80B6_612Cusize));
    let global_36 = read_u32(platform::rel(0x80B6_6130usize));
    let global_37 = read_u32(platform::rel(0x80B6_6134usize));
    let global_38 = read_u32(platform::rel(0x80B6_6138usize));
    let global_39 = read_u32(platform::rel(0x80B6_613Cusize));
    let global_40 = read_u32(platform::rel(0x80B6_6140usize));
    let global_41 = read_u32(platform::rel(0x80B6_6144usize));
    let global_42 = read_u32(platform::rel(0x80B6_6148usize));
    let global_43 = read_u32(platform::rel(0x80B6_614Cusize));
    write_u32(stack + 0xB4, global_35);
    write_u32(stack + 0xB8, global_36);
    write_u32(stack + 0xBC, global_37);
    write_u32(stack + 0xC0, global_38);
    write_u32(stack + 0xC4, global_39);
    write_u32(stack + 0xC8, global_40);
    write_u32(stack + 0xCC, global_41);
    write_u32(stack + 0xD0, global_42);
    write_u32(stack + 0xD4, global_43);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_82C0u32), platform::rel(0x80B6_6270u32), platform::rel(0x80B6_6144u32), global_42, global_41, global_40, global_39, global_38);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_82C0usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_82CCusize), local_d4);
    write_u32(platform::rel(0x80B7_82D0usize), local_d8);
    write_u32(platform::rel(0x80B7_82D4usize), local_dc);
    write_u32(platform::rel(0x80B7_82D8usize), local_c8);
    write_u32(platform::rel(0x80B7_82DCusize), local_cc);
    write_u32(platform::rel(0x80B7_82E0usize), local_d0);
    write_u32(platform::rel(0x80B7_82E4usize), local_bc);
    write_u32(platform::rel(0x80B7_82E8usize), local_c0);
    write_u32(platform::rel(0x80B7_82ECusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_82C0u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_82B0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_44 = read_u32(platform::rel(0x80B6_6150usize));
    let global_45 = read_u32(platform::rel(0x80B6_6154usize));
    let global_46 = read_u32(platform::rel(0x80B6_6158usize));
    let global_47 = read_u32(platform::rel(0x80B6_615Cusize));
    let global_48 = read_u32(platform::rel(0x80B6_6160usize));
    let global_49 = read_u32(platform::rel(0x80B6_6164usize));
    let global_50 = read_u32(platform::rel(0x80B6_6168usize));
    let global_51 = read_u32(platform::rel(0x80B6_616Cusize));
    let global_52 = read_u32(platform::rel(0x80B6_6170usize));
    write_u32(stack + 0x90, global_44);
    write_u32(stack + 0x94, global_45);
    write_u32(stack + 0x98, global_46);
    write_u32(stack + 0x9C, global_47);
    write_u32(stack + 0xA0, global_48);
    write_u32(stack + 0xA4, global_49);
    write_u32(stack + 0xA8, global_50);
    write_u32(stack + 0xAC, global_51);
    write_u32(stack + 0xB0, global_52);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8300u32), platform::rel(0x80B6_6294u32), platform::rel(0x80B6_6168u32), global_51, global_50, global_49, global_48, global_47);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_8300usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_830Cusize), local_b0);
    write_u32(platform::rel(0x80B7_8310usize), local_b4);
    write_u32(platform::rel(0x80B7_8314usize), local_b8);
    write_u32(platform::rel(0x80B7_8318usize), local_a4);
    write_u32(platform::rel(0x80B7_831Cusize), local_a8);
    write_u32(platform::rel(0x80B7_8320usize), local_ac);
    write_u32(platform::rel(0x80B7_8324usize), local_98);
    write_u32(platform::rel(0x80B7_8328usize), local_9c);
    write_u32(platform::rel(0x80B7_832Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8300u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_82F0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_53 = read_u32(platform::rel(0x80B6_6174usize));
    let global_54 = read_u32(platform::rel(0x80B6_6178usize));
    let global_55 = read_u32(platform::rel(0x80B6_617Cusize));
    let global_56 = read_u32(platform::rel(0x80B6_6180usize));
    let global_57 = read_u32(platform::rel(0x80B6_6184usize));
    let global_58 = read_u32(platform::rel(0x80B6_6188usize));
    let global_59 = read_u32(platform::rel(0x80B6_618Cusize));
    let global_60 = read_u32(platform::rel(0x80B6_6190usize));
    let global_61 = read_u32(platform::rel(0x80B6_6194usize));
    write_u32(stack + 0x6C, global_53);
    write_u32(stack + 0x70, global_54);
    write_u32(stack + 0x74, global_55);
    write_u32(stack + 0x78, global_56);
    write_u32(stack + 0x7C, global_57);
    write_u32(stack + 0x80, global_58);
    write_u32(stack + 0x84, global_59);
    write_u32(stack + 0x88, global_60);
    write_u32(stack + 0x8C, global_61);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8340u32), platform::rel(0x80B6_62B8u32), platform::rel(0x80B6_618Cu32), global_60, global_59, global_58, global_57, global_56);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_8340usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_834Cusize), local_8c);
    write_u32(platform::rel(0x80B7_8350usize), local_90);
    write_u32(platform::rel(0x80B7_8354usize), local_94);
    write_u32(platform::rel(0x80B7_8358usize), local_80);
    write_u32(platform::rel(0x80B7_835Cusize), local_84);
    write_u32(platform::rel(0x80B7_8360usize), local_88);
    write_u32(platform::rel(0x80B7_8364usize), local_74);
    write_u32(platform::rel(0x80B7_8368usize), local_78);
    write_u32(platform::rel(0x80B7_836Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8340u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_8330u32), local_78, local_74, local_88, local_84, local_80);
    let global_62 = read_u32(platform::rel(0x80B6_6198usize));
    let global_63 = read_u32(platform::rel(0x80B6_619Cusize));
    let global_64 = read_u32(platform::rel(0x80B6_61A0usize));
    let global_65 = read_u32(platform::rel(0x80B6_61A4usize));
    let global_66 = read_u32(platform::rel(0x80B6_61A8usize));
    let global_67 = read_u32(platform::rel(0x80B6_61ACusize));
    let global_68 = read_u32(platform::rel(0x80B6_61B0usize));
    let global_69 = read_u32(platform::rel(0x80B6_61B4usize));
    let global_70 = read_u32(platform::rel(0x80B6_61B8usize));
    write_u32(stack + 0x48, global_62);
    write_u32(stack + 0x4C, global_63);
    write_u32(stack + 0x50, global_64);
    write_u32(stack + 0x54, global_65);
    write_u32(stack + 0x58, global_66);
    write_u32(stack + 0x5C, global_67);
    write_u32(stack + 0x60, global_68);
    write_u32(stack + 0x64, global_69);
    write_u32(stack + 0x68, global_70);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8380u32), platform::rel(0x80B6_62DCu32), platform::rel(0x80B6_61B0u32), global_69, global_68, global_67, global_66, global_65);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8380usize), platform::rel(0x80B6_637Cu32));
    write_u32(platform::rel(0x80B7_838Cusize), local_68);
    write_u32(platform::rel(0x80B7_8390usize), local_6c);
    write_u32(platform::rel(0x80B7_8394usize), local_70);
    write_u32(platform::rel(0x80B7_8398usize), local_5c);
    write_u32(platform::rel(0x80B7_839Cusize), local_60);
    write_u32(platform::rel(0x80B7_83A0usize), local_64);
    write_u32(platform::rel(0x80B7_83A4usize), local_50);
    write_u32(platform::rel(0x80B7_83A8usize), local_54);
    write_u32(platform::rel(0x80B7_83ACusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8380u32), platform::rel(0x80B0_3780u32), platform::rel(0x80B7_8370u32), local_54, local_50, local_64, local_60, local_5c);
    let global_71 = read_u32(platform::rel(0x80B6_61BCusize));
    let global_72 = read_u32(platform::rel(0x80B6_61C0usize));
    let global_73 = read_u32(platform::rel(0x80B6_61C4usize));
    let global_74 = read_u32(platform::rel(0x80B6_61C8usize));
    let global_75 = read_u32(platform::rel(0x80B6_61CCusize));
    let global_76 = read_u32(platform::rel(0x80B6_61D0usize));
    let global_77 = read_u32(platform::rel(0x80B6_61D4usize));
    let global_78 = read_u32(platform::rel(0x80B6_61D8usize));
    let global_79 = read_u32(platform::rel(0x80B6_61DCusize));
    write_u32(stack + 0x24, global_71);
    write_u32(stack + 0x28, global_72);
    write_u32(stack + 0x2C, global_73);
    write_u32(stack + 0x30, global_74);
    write_u32(stack + 0x34, global_75);
    write_u32(stack + 0x38, global_76);
    write_u32(stack + 0x3C, global_77);
    write_u32(stack + 0x40, global_78);
    write_u32(stack + 0x44, global_79);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_3850usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B6_61D4u32), global_78, global_77, global_76, global_75, global_74, global_73, global_72);
    call2(0x8015_F7C0, platform::rel(0x80B7_83BCu32), platform::rel(0x80B6_6300u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_83C8usize), local_44);
    write_u32(platform::rel(0x80B7_83CCusize), local_48);
    write_u32(platform::rel(0x80B7_83D0usize), local_4c);
    write_u32(platform::rel(0x80B7_83D4usize), local_38);
    write_u32(platform::rel(0x80B7_83D8usize), local_3c);
    write_u32(platform::rel(0x80B7_83DCusize), local_40);
    write_u32(platform::rel(0x80B7_83E0usize), local_2c);
    write_u32(platform::rel(0x80B7_83E4usize), local_30);
    write_u32(platform::rel(0x80B7_83E8usize), local_34);
    write_u32(platform::rel(0x80B7_83BCusize), platform::rel(0x80B6_6348u32));
    write_u32(platform::rel(0x80B7_83ECusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_83BCu32), platform::rel(0x80B0_37E0u32), platform::rel(0x80B7_83B0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_80 = read_u32(platform::rel(0x80B6_61E0usize));
    let global_81 = read_u32(platform::rel(0x80B6_61E4usize));
    let global_82 = read_u32(platform::rel(0x80B6_61E8usize));
    let global_83 = read_u32(platform::rel(0x80B6_61ECusize));
    let global_84 = read_u32(platform::rel(0x80B6_61F0usize));
    let global_85 = read_u32(platform::rel(0x80B6_61F4usize));
    let global_86 = read_u32(platform::rel(0x80B6_61F8usize));
    let global_87 = read_u32(platform::rel(0x80B6_61FCusize));
    let global_88 = read_u32(platform::rel(0x80B6_6200usize));
    write_u32(stack, global_80);
    write_u32(stack + 4, global_81);
    write_u32(stack + 8, global_82);
    write_u32(stack + 0xC, global_83);
    write_u32(stack + 0x10, global_84);
    write_u32(stack + 0x14, global_85);
    write_u32(stack + 0x18, global_86);
    write_u32(stack + 0x1C, global_87);
    write_u32(stack + 0x20, global_88);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_3840usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B6_61F8u32), global_87, global_86, global_85, global_84, global_83, global_82, global_81);
    call2(0x8015_F7C0, platform::rel(0x80B7_83FCu32), platform::rel(0x80B6_6324u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8408usize), local_20);
    write_u32(platform::rel(0x80B7_840Cusize), local_24);
    write_u32(platform::rel(0x80B7_8410usize), local_28);
    write_u32(platform::rel(0x80B7_8414usize), local_14);
    write_u32(platform::rel(0x80B7_8418usize), local_18);
    write_u32(platform::rel(0x80B7_841Cusize), local_1c);
    write_u32(platform::rel(0x80B7_8420usize), local_8);
    write_u32(platform::rel(0x80B7_8424usize), local_c);
    write_u32(platform::rel(0x80B7_8428usize), local_10);
    write_u32(platform::rel(0x80B7_83FCusize), platform::rel(0x80B6_6348u32));
    write_u32(platform::rel(0x80B7_842Cusize), result_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B7_83FCu32), platform::rel(0x80B0_37E0u32), platform::rel(0x80B7_83F0u32), local_c, local_8, local_1c, local_18, local_14);
    result_20
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B03860` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b03940_80b03860(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B0_3940usize), field_30);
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
/// - Address: `0x80B03AB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b03ab0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B04660` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b04660() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B04670` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b04670() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B047D0` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_80b04a30_80b047d0(this: usize) -> u32 {
    let global = read_u32(platform::rel(0x80B7_8488usize));
    let chosen: u32;
    if (global as i32) > 0 {
        let field_4 = read_u32(this + 4);
        if (field_4 >> 12) & 0xFF == 0 {
            let global_2 = read_u32(platform::rel(0x80B7_8488usize));
            write_u32(platform::rel(0x80B7_8488usize), global_2.wrapping_add(1));
            let field_4_2 = read_u32(this + 4);
            write_u32(this + 0x2B18, (field_4_2 & 0xF).wrapping_add(2));
            write_u32(this + 0x2B2C, (field_4_2 >> 20) & 1);
            call2(platform::rel(0x80B0_4A30usize), this as u32, (field_4_2 & 0xF).wrapping_add(2));
            call1(platform::rel(0x80B0_4A90usize), this as u32);
            call1(platform::rel(0x80B0_4DF0usize), this as u32);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            call2(method, this as u32, platform::rel(0x80B7_8498u32));
            return 1;
        }
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        let global_3 = read_u32(platform::rel(0x80B7_8488usize));
        write_u32(platform::rel(0x80B7_8488usize), global_3.wrapping_add(1));
        let field_4_3 = read_u32(this + 4);
        write_u32(this + 0x2B18, (field_4_3 & 0xF).wrapping_add(2));
        write_u32(this + 0x2B2C, (field_4_3 >> 20) & 1);
        call2(platform::rel(0x80B0_4A30usize), this as u32, (field_4_3 & 0xF).wrapping_add(2));
        call1(platform::rel(0x80B0_4A90usize), this as u32);
        call1(platform::rel(0x80B0_4DF0usize), this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B7_8498u32));
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B049C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b049c0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B049D0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8016a5d0_80b049d0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        call1(platform::rel(0x80B0_4D80usize), this as u32);
    }
    let global = read_u32(platform::rel(0x80B7_8488usize));
    write_u32(platform::rel(0x80B7_8488usize), global.wrapping_sub(1));
    if (global.wrapping_sub(1) as i32) < 0 {
        write_u32(platform::rel(0x80B7_8488usize), 0);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05710` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05710() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05720` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05720() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05730` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05730() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05890` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05B40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05b40() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B05B50` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_d4_80b05b50(this: usize) -> u32 {
    let field_2b24 = read_u16(this + 0x2B24) as i16 as u32;
    write_u16(this + 0x2B24, field_2b24.wrapping_sub(1) as u16);
    if (field_2b24.wrapping_sub(1) as i16 as u32) != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let field_2b28 = read_u32(this + 0x2B28);
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, field_2b28);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05C30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05c30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05C40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05c40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05DE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05de0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B05EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b05ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B06110` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b06110() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B06280` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_802dca98_80b06280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x8B8), platform::rel(0x80B0_3D80u32), 0x1B8, 0x14);
        call4(0x802D_CA98, arg3.wrapping_add(0x540), platform::rel(0x80B0_3E20u32), 0x1BC, 2);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B06320` (`d_enemiesNP`), 1452 bytes.
pub unsafe fn step_through_8015f7c0_80b06320() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_1A58usize));
    let global_2 = read_f32(platform::rel(0x80B3_1A5Cusize));
    let global_3 = read_f32(platform::rel(0x80B3_1AB4usize));
    let global_4 = read_u32(platform::rel(0x80B6_6730usize));
    let global_5 = read_u32(platform::rel(0x80B6_6734usize));
    let global_6 = read_u32(platform::rel(0x80B6_6738usize));
    let global_7 = read_u32(platform::rel(0x80B6_673Cusize));
    let global_8 = read_u32(platform::rel(0x80B6_6740usize));
    let global_9 = read_u32(platform::rel(0x80B6_6744usize));
    let global_10 = read_u32(platform::rel(0x80B6_6748usize));
    let global_11 = read_u32(platform::rel(0x80B6_674Cusize));
    let global_12 = read_u32(platform::rel(0x80B6_6750usize));
    write_f32(platform::rel(0x80B7_8460usize), global);
    write_f32(platform::rel(0x80B7_8464usize), global);
    write_f32(platform::rel(0x80B7_8468usize), global);
    write_f32(platform::rel(0x80B7_846Cusize), global_2);
    write_f32(platform::rel(0x80B7_8470usize), global);
    write_f32(platform::rel(0x80B7_8474usize), global_3);
    write_f32(platform::rel(0x80B7_8478usize), global_3);
    write_f32(platform::rel(0x80B7_847Cusize), global);
    write_f32(platform::rel(0x80B7_8480usize), global_2);
    write_f32(platform::rel(0x80B7_8484usize), global);
    write_u32(stack + 0xD8, global_4);
    write_u32(stack + 0xDC, global_5);
    write_u32(stack + 0xE0, global_6);
    write_u32(stack + 0xE4, global_7);
    write_u32(stack + 0xE8, global_8);
    write_u32(stack + 0xEC, global_9);
    write_u32(stack + 0xF0, global_10);
    write_u32(stack + 0xF4, global_11);
    write_u32(stack + 0xF8, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_8498u32), platform::rel(0x80B6_682Cu32), platform::rel(0x80B6_6748u32), global_11, global_10, global_9, global_8, global_7, global_2, global);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_8498usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_84A4usize), local_f8);
    write_u32(platform::rel(0x80B7_84A8usize), local_fc);
    write_u32(platform::rel(0x80B7_84ACusize), local_100);
    write_u32(platform::rel(0x80B7_84B0usize), local_ec);
    write_u32(platform::rel(0x80B7_84B4usize), local_f0);
    write_u32(platform::rel(0x80B7_84B8usize), local_f4);
    write_u32(platform::rel(0x80B7_84BCusize), local_e0);
    write_u32(platform::rel(0x80B7_84C0usize), local_e4);
    write_u32(platform::rel(0x80B7_84C4usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8498u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_848Cu32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_13 = read_u32(platform::rel(0x80B6_6754usize));
    let global_14 = read_u32(platform::rel(0x80B6_6758usize));
    let global_15 = read_u32(platform::rel(0x80B6_675Cusize));
    let global_16 = read_u32(platform::rel(0x80B6_6760usize));
    let global_17 = read_u32(platform::rel(0x80B6_6764usize));
    let global_18 = read_u32(platform::rel(0x80B6_6768usize));
    let global_19 = read_u32(platform::rel(0x80B6_676Cusize));
    let global_20 = read_u32(platform::rel(0x80B6_6770usize));
    let global_21 = read_u32(platform::rel(0x80B6_6774usize));
    write_u32(stack + 0xB4, global_13);
    write_u32(stack + 0xB8, global_14);
    write_u32(stack + 0xBC, global_15);
    write_u32(stack + 0xC0, global_16);
    write_u32(stack + 0xC4, global_17);
    write_u32(stack + 0xC8, global_18);
    write_u32(stack + 0xCC, global_19);
    write_u32(stack + 0xD0, global_20);
    write_u32(stack + 0xD4, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_84D8u32), platform::rel(0x80B6_684Cu32), platform::rel(0x80B6_676Cu32), global_20, global_19, global_18, global_17, global_16);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_84D8usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_84E4usize), local_d4);
    write_u32(platform::rel(0x80B7_84E8usize), local_d8);
    write_u32(platform::rel(0x80B7_84ECusize), local_dc);
    write_u32(platform::rel(0x80B7_84F0usize), local_c8);
    write_u32(platform::rel(0x80B7_84F4usize), local_cc);
    write_u32(platform::rel(0x80B7_84F8usize), local_d0);
    write_u32(platform::rel(0x80B7_84FCusize), local_bc);
    write_u32(platform::rel(0x80B7_8500usize), local_c0);
    write_u32(platform::rel(0x80B7_8504usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_84D8u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_84C8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_22 = read_u32(platform::rel(0x80B6_6778usize));
    let global_23 = read_u32(platform::rel(0x80B6_677Cusize));
    let global_24 = read_u32(platform::rel(0x80B6_6780usize));
    let global_25 = read_u32(platform::rel(0x80B6_6784usize));
    let global_26 = read_u32(platform::rel(0x80B6_6788usize));
    let global_27 = read_u32(platform::rel(0x80B6_678Cusize));
    let global_28 = read_u32(platform::rel(0x80B6_6790usize));
    let global_29 = read_u32(platform::rel(0x80B6_6794usize));
    let global_30 = read_u32(platform::rel(0x80B6_6798usize));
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
    method_call(platform::rel(0x80B7_8518u32), platform::rel(0x80B6_6870u32), platform::rel(0x80B6_6790u32), global_29, global_28, global_27, global_26, global_25);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_8518usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_8524usize), local_b0);
    write_u32(platform::rel(0x80B7_8528usize), local_b4);
    write_u32(platform::rel(0x80B7_852Cusize), local_b8);
    write_u32(platform::rel(0x80B7_8530usize), local_a4);
    write_u32(platform::rel(0x80B7_8534usize), local_a8);
    write_u32(platform::rel(0x80B7_8538usize), local_ac);
    write_u32(platform::rel(0x80B7_853Cusize), local_98);
    write_u32(platform::rel(0x80B7_8540usize), local_9c);
    write_u32(platform::rel(0x80B7_8544usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8518u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_8508u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_31 = read_u32(platform::rel(0x80B6_679Cusize));
    let global_32 = read_u32(platform::rel(0x80B6_67A0usize));
    let global_33 = read_u32(platform::rel(0x80B6_67A4usize));
    let global_34 = read_u32(platform::rel(0x80B6_67A8usize));
    let global_35 = read_u32(platform::rel(0x80B6_67ACusize));
    let global_36 = read_u32(platform::rel(0x80B6_67B0usize));
    let global_37 = read_u32(platform::rel(0x80B6_67B4usize));
    let global_38 = read_u32(platform::rel(0x80B6_67B8usize));
    let global_39 = read_u32(platform::rel(0x80B6_67BCusize));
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
    method_call(platform::rel(0x80B7_8558u32), platform::rel(0x80B6_6890u32), platform::rel(0x80B6_67B4u32), global_38, global_37, global_36, global_35, global_34);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_8558usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_8564usize), local_8c);
    write_u32(platform::rel(0x80B7_8568usize), local_90);
    write_u32(platform::rel(0x80B7_856Cusize), local_94);
    write_u32(platform::rel(0x80B7_8570usize), local_80);
    write_u32(platform::rel(0x80B7_8574usize), local_84);
    write_u32(platform::rel(0x80B7_8578usize), local_88);
    write_u32(platform::rel(0x80B7_857Cusize), local_74);
    write_u32(platform::rel(0x80B7_8580usize), local_78);
    write_u32(platform::rel(0x80B7_8584usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8558u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_8548u32), local_78, local_74, local_88, local_84, local_80);
    let global_40 = read_u32(platform::rel(0x80B6_67C0usize));
    let global_41 = read_u32(platform::rel(0x80B6_67C4usize));
    let global_42 = read_u32(platform::rel(0x80B6_67C8usize));
    let global_43 = read_u32(platform::rel(0x80B6_67CCusize));
    let global_44 = read_u32(platform::rel(0x80B6_67D0usize));
    let global_45 = read_u32(platform::rel(0x80B6_67D4usize));
    let global_46 = read_u32(platform::rel(0x80B6_67D8usize));
    let global_47 = read_u32(platform::rel(0x80B6_67DCusize));
    let global_48 = read_u32(platform::rel(0x80B6_67E0usize));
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
    method_call(platform::rel(0x80B7_8598u32), platform::rel(0x80B6_68B4u32), platform::rel(0x80B6_67D8u32), global_47, global_46, global_45, global_44, global_43);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8598usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_85A4usize), local_68);
    write_u32(platform::rel(0x80B7_85A8usize), local_6c);
    write_u32(platform::rel(0x80B7_85ACusize), local_70);
    write_u32(platform::rel(0x80B7_85B0usize), local_5c);
    write_u32(platform::rel(0x80B7_85B4usize), local_60);
    write_u32(platform::rel(0x80B7_85B8usize), local_64);
    write_u32(platform::rel(0x80B7_85BCusize), local_50);
    write_u32(platform::rel(0x80B7_85C0usize), local_54);
    write_u32(platform::rel(0x80B7_85C4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8598u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_8588u32), local_54, local_50, local_64, local_60, local_5c);
    let global_49 = read_u32(platform::rel(0x80B6_67E4usize));
    let global_50 = read_u32(platform::rel(0x80B6_67E8usize));
    let global_51 = read_u32(platform::rel(0x80B6_67ECusize));
    let global_52 = read_u32(platform::rel(0x80B6_67F0usize));
    let global_53 = read_u32(platform::rel(0x80B6_67F4usize));
    let global_54 = read_u32(platform::rel(0x80B6_67F8usize));
    let global_55 = read_u32(platform::rel(0x80B6_67FCusize));
    let global_56 = read_u32(platform::rel(0x80B6_6800usize));
    let global_57 = read_u32(platform::rel(0x80B6_6804usize));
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
    method_call(platform::rel(0x80B7_85D8u32), platform::rel(0x80B6_68D8u32), platform::rel(0x80B6_67FCu32), global_56, global_55, global_54, global_53, global_52);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_85D8usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_85E4usize), local_44);
    write_u32(platform::rel(0x80B7_85E8usize), local_48);
    write_u32(platform::rel(0x80B7_85ECusize), local_4c);
    write_u32(platform::rel(0x80B7_85F0usize), local_38);
    write_u32(platform::rel(0x80B7_85F4usize), local_3c);
    write_u32(platform::rel(0x80B7_85F8usize), local_40);
    write_u32(platform::rel(0x80B7_85FCusize), local_2c);
    write_u32(platform::rel(0x80B7_8600usize), local_30);
    write_u32(platform::rel(0x80B7_8604usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_85D8u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_85C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_58 = read_u32(platform::rel(0x80B6_6808usize));
    let global_59 = read_u32(platform::rel(0x80B6_680Cusize));
    let global_60 = read_u32(platform::rel(0x80B6_6810usize));
    let global_61 = read_u32(platform::rel(0x80B6_6814usize));
    let global_62 = read_u32(platform::rel(0x80B6_6818usize));
    let global_63 = read_u32(platform::rel(0x80B6_681Cusize));
    let global_64 = read_u32(platform::rel(0x80B6_6820usize));
    let global_65 = read_u32(platform::rel(0x80B6_6824usize));
    let global_66 = read_u32(platform::rel(0x80B6_6828usize));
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
    method_call(platform::rel(0x80B7_8618u32), platform::rel(0x80B6_68FCu32), platform::rel(0x80B6_6820u32), global_65, global_64, global_63, global_62, global_61);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8618usize), platform::rel(0x80B6_691Cu32));
    write_u32(platform::rel(0x80B7_8624usize), local_20);
    write_u32(platform::rel(0x80B7_8628usize), local_24);
    write_u32(platform::rel(0x80B7_862Cusize), local_28);
    write_u32(platform::rel(0x80B7_8630usize), local_14);
    write_u32(platform::rel(0x80B7_8634usize), local_18);
    write_u32(platform::rel(0x80B7_8638usize), local_1c);
    write_u32(platform::rel(0x80B7_863Cusize), global_58);
    write_u32(platform::rel(0x80B7_8640usize), local_c);
    write_u32(platform::rel(0x80B7_8644usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80B7_8618u32), platform::rel(0x80B0_68D0u32), platform::rel(0x80B7_8608u32), local_c, global_58, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B06930` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b06930(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B069C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b069c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80B06AC0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn create_80b06ac0() -> u32 {
    let result = call1(0x8016_28C0, 0x6E0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_69D0u32));
        call2(0x800C_0D70, result.wrapping_add(0x528), platform::rel(0x80B6_69D0u32));
        call1(0x8006_9020, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x630) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x634));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80B06B30` (`d_enemiesNP`), 108 bytes.
pub unsafe fn create_80b06b30() -> u32 {
    let result = call1(0x8016_28C0, 0x6E0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_69D0u32));
        call2(0x800C_0D70, result.wrapping_add(0x528), platform::rel(0x80B6_69D0u32));
        call1(0x8006_9020, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x630) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x634));
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B06FF0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80b07350_80b06ff0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_6c6 = u32::from(read_u8(this + 0x6C6));
    if field_6c6 == 0 {
        let field_690 = read_u32(this + 0x690);
        if field_690 == 1 {
            call1(platform::rel(0x80B0_7350usize), this as u32);
        }
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable = read_u32(result_3 as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_4 = call2(method_3, result_3, platform::rel(0x80B7_8708u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
            return 1;
        }
        call2(0x8006_4F50, this as u32, 0);
    } else {
        let result_6 = call1(0x8016_2590, this as u32);
        if result_6 != 0 {
            let field_8e0 = read_f32(result_6.wrapping_add(0x8E0) as usize);
            write_f32(this + 0xAC, field_8e0);
            let global = read_f32(platform::rel(0x80B2_A7C0usize));
            let field_8e4 = read_f32(result_6.wrapping_add(0x8E4) as usize);
            write_f32(this + 0xB0, field_8e4);
            let field_8e8 = read_f32(result_6.wrapping_add(0x8E8) as usize);
            write_f32(this + 0xB4, field_8e8);
            write_f32(this + 0xB0, fadds(f64::from(field_8e4), f64::from(global)));
            let field_8f8 = read_f32(result_6.wrapping_add(0x8F8) as usize);
            write_f32(this + 0xDC, field_8f8);
            write_f32(this + 0xE0, field_8f8);
            write_f32(this + 0xE4, field_8f8);
        }
    }
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B070F0` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_80064af0_80b070f0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_6c5 = u32::from(read_u8(this + 0x6C5));
    if field_6c5 == 0 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 0xC, field_ac);
        write_f32(stack + 0x10, field_b0);
        write_f32(stack + 0x14, field_b4);
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(stack + 4, field_100 as u16);
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        write_u16(stack + 6, field_102 as u16);
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(stack + 8, field_104 as u16);
        let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((stack + 0xC) as u32, (stack + 4) as u32, 1, field_b0, field_ac);
        let local_1c = read_f32(stack + 0x14);
        let local_18 = read_f32(stack + 0x10);
        let local_14 = read_f32(stack + 0xC);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, local_14, local_18, local_1c);
        let local_e = u32::from(read_u16(stack + 6));
        write_u16(stack, local_e as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x634) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x634) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x634) as u32, 0);
        let object_634 = read_u32(this + 0x634) as usize;
        let method = read_u32(object_634 + 0x14) as usize;
        call1(method, (this + 0x634) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B071D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b071d0() -> u32 {
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07980` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b078c0_80b07980(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B0_78C0usize), arg3);
    result
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07990` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b078c0_80b07990(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B0_78C0usize), arg3);
    result
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B079A0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b079a0(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B079D0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b079d0(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07A00` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b07a00(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B07A30` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b07a30() -> u32 {
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07A40` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b07a40(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07A70` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b07a70(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07AA0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b07aa0(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls `0x80B078C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07AD0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80b078c0_80b07ad0(arg3: u32) -> u32 {
    call1(platform::rel(0x80B0_78C0usize), arg3);
    1
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x80B07B00` (`d_enemiesNP`), 92 bytes.
pub unsafe fn call_slot_6c_80b07b00(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c != 3 {
        if field_38c != 0 {
            return 1;
        }
    }
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    write_u8(object_4_2 + 0x6C2, field_0 as u8);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B07B60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b07b60() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B07B70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b07b70() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B07B80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07b80() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B07B90` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_virtual_80b07b90(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 == 1 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_3, result, platform::rel(0x80B7_86C8u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
            let field_6a0 = read_u32(this + 0x6A0);
            let chosen_3: u32;
            if field_6a0 != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60 + 0xD4) as usize;
                let result_3 = call2(method_2, this as u32, platform::rel(0x80B7_8748u32));
                chosen_3 = result_3;
            } else {
                chosen_3 = result_2;
            }
            chosen_2 = chosen_3;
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
/// - Address: `0x80B07CC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07cc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B07CD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07cd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B07D50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07d50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B07D60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07d60() {
}

/// Stores 10 fields, starting at `+0x6C0`.
///
/// # Original (untabled)
/// - Address: `0x80B07E70` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_6c0_80b07e70(this: usize) -> f32 {
    write_u16(this + 0x6C0, 0);
    let global = read_f32(platform::rel(0x80B3_1B7Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_1BA0usize));
    let global_3 = read_f32(platform::rel(0x80B3_1BA4usize));
    let global_4 = read_f32(platform::rel(0x80B3_1BA8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_3);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global);
    write_u16(this + 0x6BA, 0);
    write_u8(this + 0x6C3, 0);
    global_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B07EC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b07ec0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B080A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b080a0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B08160` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b08160() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B08170` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b08170() -> u32 {
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B08180` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_80169d20_80b08180(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x634), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x614), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x528) != 0 {
            if arg3.wrapping_add(0x594) != 0 {
                if arg3.wrapping_add(0x594) != 0 {
                    if arg3.wrapping_add(0x5D4) != 0 {
                        if arg3.wrapping_add(0x5D4) != 0 {
                            if arg3.wrapping_add(0x5EC) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5EC), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x598) != 0 {
                        if arg3.wrapping_add(0x598) != 0 {
                            if arg3.wrapping_add(0x5B0) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5B0), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x528), platform::rel(0x80A0_0240u32), 8, 7);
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
/// - Address: `0x80B08270` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80b08270() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_6C50usize));
    let global_2 = read_u32(platform::rel(0x80B6_6C54usize));
    let global_3 = read_u32(platform::rel(0x80B6_6C58usize));
    let global_4 = read_u32(platform::rel(0x80B6_6C5Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_6C60usize));
    let global_6 = read_u32(platform::rel(0x80B6_6C64usize));
    let global_7 = read_u32(platform::rel(0x80B6_6C68usize));
    let global_8 = read_u32(platform::rel(0x80B6_6C6Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_6C70usize));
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
    method_call(platform::rel(0x80B7_8688u32), platform::rel(0x80B6_6CE0u32), platform::rel(0x80B6_6C68u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_8688usize), platform::rel(0x80B6_6D70u32));
    write_u32(platform::rel(0x80B7_8694usize), local_8c);
    write_u32(platform::rel(0x80B7_8698usize), local_90);
    write_u32(platform::rel(0x80B7_869Cusize), local_94);
    write_u32(platform::rel(0x80B7_86A0usize), local_80);
    write_u32(platform::rel(0x80B7_86A4usize), local_84);
    write_u32(platform::rel(0x80B7_86A8usize), local_88);
    write_u32(platform::rel(0x80B7_86ACusize), local_74);
    write_u32(platform::rel(0x80B7_86B0usize), local_78);
    write_u32(platform::rel(0x80B7_86B4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8688u32), platform::rel(0x80B0_85B0u32), platform::rel(0x80B7_8678u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B6_6C74usize));
    let global_11 = read_u32(platform::rel(0x80B6_6C78usize));
    let global_12 = read_u32(platform::rel(0x80B6_6C7Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_6C80usize));
    let global_14 = read_u32(platform::rel(0x80B6_6C84usize));
    let global_15 = read_u32(platform::rel(0x80B6_6C88usize));
    let global_16 = read_u32(platform::rel(0x80B6_6C8Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_6C90usize));
    let global_18 = read_u32(platform::rel(0x80B6_6C94usize));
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
    method_call(platform::rel(0x80B7_86C8u32), platform::rel(0x80B6_6D08u32), platform::rel(0x80B6_6C8Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_86C8usize), platform::rel(0x80B6_6D70u32));
    write_u32(platform::rel(0x80B7_86D4usize), local_68);
    write_u32(platform::rel(0x80B7_86D8usize), local_6c);
    write_u32(platform::rel(0x80B7_86DCusize), local_70);
    write_u32(platform::rel(0x80B7_86E0usize), local_5c);
    write_u32(platform::rel(0x80B7_86E4usize), local_60);
    write_u32(platform::rel(0x80B7_86E8usize), local_64);
    write_u32(platform::rel(0x80B7_86ECusize), local_50);
    write_u32(platform::rel(0x80B7_86F0usize), local_54);
    write_u32(platform::rel(0x80B7_86F4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_86C8u32), platform::rel(0x80B0_85B0u32), platform::rel(0x80B7_86B8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B6_6C98usize));
    let global_20 = read_u32(platform::rel(0x80B6_6C9Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_6CA0usize));
    let global_22 = read_u32(platform::rel(0x80B6_6CA4usize));
    let global_23 = read_u32(platform::rel(0x80B6_6CA8usize));
    let global_24 = read_u32(platform::rel(0x80B6_6CACusize));
    let global_25 = read_u32(platform::rel(0x80B6_6CB0usize));
    let global_26 = read_u32(platform::rel(0x80B6_6CB4usize));
    let global_27 = read_u32(platform::rel(0x80B6_6CB8usize));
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
    method_call(platform::rel(0x80B7_8708u32), platform::rel(0x80B6_6D28u32), platform::rel(0x80B6_6CB0u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8708usize), platform::rel(0x80B6_6D70u32));
    write_u32(platform::rel(0x80B7_8714usize), local_44);
    write_u32(platform::rel(0x80B7_8718usize), local_48);
    write_u32(platform::rel(0x80B7_871Cusize), local_4c);
    write_u32(platform::rel(0x80B7_8720usize), local_38);
    write_u32(platform::rel(0x80B7_8724usize), local_3c);
    write_u32(platform::rel(0x80B7_8728usize), local_40);
    write_u32(platform::rel(0x80B7_872Cusize), local_2c);
    write_u32(platform::rel(0x80B7_8730usize), local_30);
    write_u32(platform::rel(0x80B7_8734usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8708u32), platform::rel(0x80B0_85B0u32), platform::rel(0x80B7_86F8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B6_6CBCusize));
    let global_29 = read_u32(platform::rel(0x80B6_6CC0usize));
    let global_30 = read_u32(platform::rel(0x80B6_6CC4usize));
    let global_31 = read_u32(platform::rel(0x80B6_6CC8usize));
    let global_32 = read_u32(platform::rel(0x80B6_6CCCusize));
    let global_33 = read_u32(platform::rel(0x80B6_6CD0usize));
    let global_34 = read_u32(platform::rel(0x80B6_6CD4usize));
    let global_35 = read_u32(platform::rel(0x80B6_6CD8usize));
    let global_36 = read_u32(platform::rel(0x80B6_6CDCusize));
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
    method_call(platform::rel(0x80B7_8748u32), platform::rel(0x80B6_6D4Cu32), platform::rel(0x80B6_6CD4u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8748usize), platform::rel(0x80B6_6D70u32));
    write_u32(platform::rel(0x80B7_8754usize), local_20);
    write_u32(platform::rel(0x80B7_8758usize), local_24);
    write_u32(platform::rel(0x80B7_875Cusize), local_28);
    write_u32(platform::rel(0x80B7_8760usize), local_14);
    write_u32(platform::rel(0x80B7_8764usize), local_18);
    write_u32(platform::rel(0x80B7_8768usize), local_1c);
    write_u32(platform::rel(0x80B7_876Cusize), global_28);
    write_u32(platform::rel(0x80B7_8770usize), local_c);
    write_u32(platform::rel(0x80B7_8774usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_8748u32), platform::rel(0x80B0_85B0u32), platform::rel(0x80B7_8738u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B08610` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b08610(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B086A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b086a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x800B30C0`.
///
/// # Original (untabled)
/// - Address: `0x80B088C0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn call_800b30c0_80b088c0(this: usize) -> f32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32) -> f32);
    let result = method_call(this as u32);
    let field_5e4 = read_f32(this + 0x5E4);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_5ec = read_f32(this + 0x5EC);
    let field_5e8 = read_f32(this + 0x5E8);
    write_f32(stack + 0xC, field_ac);
    let global = read_f32(platform::rel(0x80B3_1C3Cusize));
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, field_5e4);
    write_f32(stack + 4, field_5e8);
    write_f32(stack + 8, field_5ec);
    let chosen: f32;
    if result > field_5e4 {
        chosen = fsubs(f64::from(field_5e4), f64::from(result));
    } else {
        let chosen_2: f32;
        if result < field_ac {
            chosen_2 = fsubs(f64::from(field_ac), f64::from(result));
        } else {
            chosen_2 = global;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 5 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80B08C90` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_164_80b08c90(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_1C40usize));
    let global_2 = read_f32(platform::rel(0x80B3_1C3Cusize));
    let global_3 = read_f32(platform::rel(0x80B3_1C44usize));
    let global_4 = read_f32(platform::rel(0x80B3_1C48usize));
    let global_5 = read_f32(platform::rel(0x80B3_1C4Cusize));
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global_4);
    write_f32(this + 0x60C, global_5);
    global_4
}

/// Calls `0x80B08950`.
///
/// # Original (untabled)
/// - Address: `0x80B08CD0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_80b08950_80b08cd0(this: usize) -> u32 {
    call1(platform::rel(0x80B0_8950usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_1C3Cusize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x360, 1);
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B08D10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b08d10() {
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80B08E60` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80b08e60(this: usize) {
    let global = read_f32(platform::rel(0x80B3_1C3Cusize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B08E70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b08e70() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B08E80` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80b08b40_80b08e80(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2B8) as usize;
    call1(method_2, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_10c = read_f32(this + 0x10C);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_10c)));
    let method_call = platform::guest_fn!(platform::rel(0x80B0_8B40usize), fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_5e4 = read_f32(this + 0x5E4);
    let chosen: u32;
    if field_ac_2 >= field_5e4 {
        let field_69c = read_u32(this + 0x69C);
        write_f32(this + 0xAC, field_5e4);
        write_u16(this + 0x500, field_69c as u16);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, 0x8035_3BA4, field_ac_2);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Returns 160.
///
/// # Original (untabled)
/// - Address: `0x80B08F10` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_160_80b08f10() -> u32 {
    0xA0
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80B08F20` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_4_80b08f20(this: usize, arg4: usize) -> f32 {
    let field_ac = read_f32(arg4 + 0xAC);
    let global = read_f32(platform::rel(0x80B3_1C58usize));
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_b0 = read_f32(arg4 + 0xB0);
    write_f32(this + 4, field_b0);
    write_f32(this, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(this + 8, field_b4);
    global
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80B08F50` (`d_enemiesNP`), 20 bytes.
pub unsafe fn query_b8_80b08f50(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    -(fsubs(f64::from(field_ac), f64::from(field_b8)))
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B08F70` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_8008c260_80b08f70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8008_C260, arg3.wrapping_add(0x5F0), 0xFFFF_FFFF);
            call2(0x8016_6A70, arg3.wrapping_add(0x5B8), 0xFFFF_FFFF);
            call2(0x8016_76A0, arg3.wrapping_add(0x588), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B09010` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80b092c0_80b09010() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_70A0usize));
    let global_2 = read_u32(platform::rel(0x80B6_70A4usize));
    let global_3 = read_u32(platform::rel(0x80B6_70A8usize));
    let global_4 = read_u32(platform::rel(0x80B6_70ACusize));
    let global_5 = read_u32(platform::rel(0x80B6_70B0usize));
    let global_6 = read_u32(platform::rel(0x80B6_70B4usize));
    let global_7 = read_u32(platform::rel(0x80B6_70B8usize));
    let global_8 = read_u32(platform::rel(0x80B6_70BCusize));
    let global_9 = read_u32(platform::rel(0x80B6_70C0usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_92C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B6_70B8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_8784u32), platform::rel(0x80B6_70E8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8790usize), local_44);
    write_u32(platform::rel(0x80B7_8794usize), local_48);
    write_u32(platform::rel(0x80B7_8798usize), local_4c);
    write_u32(platform::rel(0x80B7_879Cusize), local_38);
    write_u32(platform::rel(0x80B7_87A0usize), local_3c);
    write_u32(platform::rel(0x80B7_87A4usize), local_40);
    write_u32(platform::rel(0x80B7_87A8usize), local_2c);
    write_u32(platform::rel(0x80B7_87ACusize), local_30);
    write_u32(platform::rel(0x80B7_87B0usize), local_34);
    write_u32(platform::rel(0x80B7_8784usize), platform::rel(0x80B6_7138u32));
    write_u32(platform::rel(0x80B7_87B4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8784u32), platform::rel(0x80B0_9250u32), platform::rel(0x80B7_8778u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B6_70C4usize));
    let global_11 = read_u32(platform::rel(0x80B6_70C8usize));
    let global_12 = read_u32(platform::rel(0x80B6_70CCusize));
    let global_13 = read_u32(platform::rel(0x80B6_70D0usize));
    let global_14 = read_u32(platform::rel(0x80B6_70D4usize));
    let global_15 = read_u32(platform::rel(0x80B6_70D8usize));
    let global_16 = read_u32(platform::rel(0x80B6_70DCusize));
    let global_17 = read_u32(platform::rel(0x80B6_70E0usize));
    let global_18 = read_u32(platform::rel(0x80B6_70E4usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_92B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_70DCu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_87C4u32), platform::rel(0x80B6_7110u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_87D0usize), local_20);
    write_u32(platform::rel(0x80B7_87D4usize), local_24);
    write_u32(platform::rel(0x80B7_87D8usize), local_28);
    write_u32(platform::rel(0x80B7_87DCusize), local_14);
    write_u32(platform::rel(0x80B7_87E0usize), local_18);
    write_u32(platform::rel(0x80B7_87E4usize), local_1c);
    write_u32(platform::rel(0x80B7_87E8usize), local_8);
    write_u32(platform::rel(0x80B7_87ECusize), local_c);
    write_u32(platform::rel(0x80B7_87F0usize), local_10);
    write_u32(platform::rel(0x80B7_87C4usize), platform::rel(0x80B6_7138u32));
    write_u32(platform::rel(0x80B7_87F4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_87C4u32), platform::rel(0x80B0_9250u32), platform::rel(0x80B7_87B8u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B092D0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b093b0_80b092d0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B0_93B0usize), field_30);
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
/// - Address: `0x80B09520` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b09520(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x800B30C0`.
///
/// # Original (untabled)
/// - Address: `0x80B09740` (`d_enemiesNP`), 132 bytes.
pub unsafe fn call_800b30c0_80b09740(this: usize) -> f32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32) -> f32);
    let result = method_call(this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_5ec = read_f32(this + 0x5EC);
    let field_5e8 = read_f32(this + 0x5E8);
    let field_5e4 = read_f32(this + 0x5E4);
    write_f32(stack + 0xC, field_ac);
    let global = read_f32(platform::rel(0x80B3_1CCCusize));
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, field_5e4);
    write_f32(stack + 4, field_5e8);
    write_f32(stack + 8, field_5ec);
    let chosen: f32;
    if result > field_ac {
        chosen = fsubs(f64::from(field_ac), f64::from(result));
    } else {
        let chosen_2: f32;
        if result < field_5e4 {
            chosen_2 = fsubs(f64::from(field_5e4), f64::from(result));
        } else {
            chosen_2 = global;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 5 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80B09B10` (`d_enemiesNP`), 52 bytes.
pub unsafe fn copy_into_164_80b09b10(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_1CD0usize));
    let global_2 = read_f32(platform::rel(0x80B3_1CCCusize));
    let global_3 = read_f32(platform::rel(0x80B3_1CD4usize));
    let global_4 = read_f32(platform::rel(0x80B3_1CD8usize));
    let global_5 = read_f32(platform::rel(0x80B3_1CDCusize));
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global_4);
    write_f32(this + 0x60C, global_5);
    global_4
}

/// Calls `0x80B097D0`.
///
/// # Original (untabled)
/// - Address: `0x80B09B50` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_80b097d0_80b09b50(this: usize) -> u32 {
    call1(platform::rel(0x80B0_97D0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_1CCCusize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x360, 1);
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B09B90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b09b90() {
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80B09CE0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80b09ce0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_1CCCusize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B09CF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b09cf0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B09D00` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80b099c0_80b09d00(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2B8) as usize;
    call1(method_2, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_10c = read_f32(this + 0x10C);
    write_f32(this + 0xAC, fsubs(f64::from(field_ac), f64::from(field_10c)));
    let method_call = platform::guest_fn!(platform::rel(0x80B0_99C0usize), fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_5e4 = read_f32(this + 0x5E4);
    let chosen: u32;
    if field_ac_2 <= field_5e4 {
        let field_69c = read_u32(this + 0x69C);
        write_f32(this + 0xAC, field_5e4);
        write_u16(this + 0x500, field_69c as u16);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, 0x8035_3BA4, field_ac_2);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80B09D90` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_4_80b09d90(this: usize, arg4: usize) -> f32 {
    let field_ac = read_f32(arg4 + 0xAC);
    let global = read_f32(platform::rel(0x80B3_1CE8usize));
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_b0 = read_f32(arg4 + 0xB0);
    write_f32(this + 4, field_b0);
    write_f32(this, fsubs(f64::from(field_ac), f64::from(global)));
    write_f32(this + 8, field_b4);
    field_ac
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80B09DC0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_b8_80b09dc0(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b8 = read_f32(this + 0xB8);
    fsubs(f64::from(field_ac), f64::from(field_b8))
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B09E70` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80b0a120_80b09e70() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_7498usize));
    let global_2 = read_u32(platform::rel(0x80B6_749Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_74A0usize));
    let global_4 = read_u32(platform::rel(0x80B6_74A4usize));
    let global_5 = read_u32(platform::rel(0x80B6_74A8usize));
    let global_6 = read_u32(platform::rel(0x80B6_74ACusize));
    let global_7 = read_u32(platform::rel(0x80B6_74B0usize));
    let global_8 = read_u32(platform::rel(0x80B6_74B4usize));
    let global_9 = read_u32(platform::rel(0x80B6_74B8usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_A120usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B6_74B0u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_8804u32), platform::rel(0x80B6_74E0u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8810usize), local_44);
    write_u32(platform::rel(0x80B7_8814usize), local_48);
    write_u32(platform::rel(0x80B7_8818usize), local_4c);
    write_u32(platform::rel(0x80B7_881Cusize), local_38);
    write_u32(platform::rel(0x80B7_8820usize), local_3c);
    write_u32(platform::rel(0x80B7_8824usize), local_40);
    write_u32(platform::rel(0x80B7_8828usize), local_2c);
    write_u32(platform::rel(0x80B7_882Cusize), local_30);
    write_u32(platform::rel(0x80B7_8830usize), local_34);
    write_u32(platform::rel(0x80B7_8804usize), platform::rel(0x80B6_7534u32));
    write_u32(platform::rel(0x80B7_8834usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8804u32), platform::rel(0x80B0_A0B0u32), platform::rel(0x80B7_87F8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B6_74BCusize));
    let global_11 = read_u32(platform::rel(0x80B6_74C0usize));
    let global_12 = read_u32(platform::rel(0x80B6_74C4usize));
    let global_13 = read_u32(platform::rel(0x80B6_74C8usize));
    let global_14 = read_u32(platform::rel(0x80B6_74CCusize));
    let global_15 = read_u32(platform::rel(0x80B6_74D0usize));
    let global_16 = read_u32(platform::rel(0x80B6_74D4usize));
    let global_17 = read_u32(platform::rel(0x80B6_74D8usize));
    let global_18 = read_u32(platform::rel(0x80B6_74DCusize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_A110usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_74D4u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_8844u32), platform::rel(0x80B6_7508u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8850usize), local_20);
    write_u32(platform::rel(0x80B7_8854usize), local_24);
    write_u32(platform::rel(0x80B7_8858usize), local_28);
    write_u32(platform::rel(0x80B7_885Cusize), local_14);
    write_u32(platform::rel(0x80B7_8860usize), local_18);
    write_u32(platform::rel(0x80B7_8864usize), local_1c);
    write_u32(platform::rel(0x80B7_8868usize), local_8);
    write_u32(platform::rel(0x80B7_886Cusize), local_c);
    write_u32(platform::rel(0x80B7_8870usize), local_10);
    write_u32(platform::rel(0x80B7_8844usize), platform::rel(0x80B6_7534u32));
    write_u32(platform::rel(0x80B7_8874usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_8844u32), platform::rel(0x80B0_A0B0u32), platform::rel(0x80B7_8838u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0A130` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b0a210_80b0a130(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B0_A210usize), field_30);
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
/// - Address: `0x80B0A380` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b0a380(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0A550` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_8008c330_80b0a550(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_35c & field_4) | (field_358 & field_0) != 0 {
        let field_5dc = read_u32(this + 0x5DC);
        if field_5dc != 0 {
            return this as u32;
        }
        write_u32(this + 0x5DC, 1);
        let result = call4(0x8008_C330, (this + 0x148) as u32, field_35c & field_4, field_358, field_35c);
        return result;
    }
    let field_5dc_2 = read_u32(this + 0x5DC);
    if field_5dc_2 == 0 {
        return this as u32;
    }
    write_u32(this + 0x5DC, 0);
    let result_2 = call4(0x8008_C380, (this + 0x148) as u32, field_35c & field_4, field_358, field_35c);
    result_2
}

/// Calls `0x800954A0`.
///
/// # Original (untabled)
/// - Address: `0x80B0A5C0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_800954a0_80b0a5c0(this: usize) -> u32 {
    let result = call1(0x8009_54A0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_5dc = read_u32(this + 0x5DC);
        chosen = (0u32.wrapping_sub(field_5dc) | field_5dc) >> 31;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0A610` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80168d80_80b0a610(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x584) != 0 {
                    call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
                }
                call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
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
/// - Address: `0x80B0A6A0` (`d_enemiesNP`), 472 bytes.
pub unsafe fn create_80b0a6a0() -> u32 {
    let result = call1(0x8016_28C0, 0xC08);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_3F5Cu32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B3_3F5Cu32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x590) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x594));
        write_u32(result.wrapping_add(0x588) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5B0) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x5B4));
        write_u32(result.wrapping_add(0x5F4) as usize, 0);
        write_u32(result.wrapping_add(0x5F8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5FC) as usize, 0);
        write_u32(result.wrapping_add(0x600) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x604));
        write_u32(result.wrapping_add(0x5F8) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x620) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x62C));
        call1(0x802D_7AA0, result.wrapping_add(0x744));
        write_u32(result.wrapping_add(0x744) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x858) as usize, 0);
        write_u32(result.wrapping_add(0x85C) as usize, 0);
        write_u8(result.wrapping_add(0x860) as usize, 0);
        write_u8(result.wrapping_add(0x861) as usize, 0);
        write_u32(result.wrapping_add(0x864) as usize, 0);
        write_u32(result.wrapping_add(0x868) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x86C));
        write_u32(result.wrapping_add(0x86C) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x980) as usize, 0);
        write_u32(result.wrapping_add(0x984) as usize, 0);
        write_u8(result.wrapping_add(0x988) as usize, 0);
        write_u8(result.wrapping_add(0x989) as usize, 0);
        write_u32(result.wrapping_add(0x98C) as usize, 0);
        write_u32(result.wrapping_add(0x990) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_78B0u32));
        write_u32(result.wrapping_add(0x9B4) as usize, 0);
        call2(0x802D_7AA0, result.wrapping_add(0x9B8), platform::rel(0x80B6_78B0u32));
        write_u32(result.wrapping_add(0x9B8) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0xACC) as usize, 0);
        write_u32(result.wrapping_add(0xAD0) as usize, 0);
        write_u8(result.wrapping_add(0xAD4) as usize, 0);
        write_u8(result.wrapping_add(0xAD5) as usize, 0);
        write_u32(result.wrapping_add(0xAD8) as usize, 0);
        write_u32(result.wrapping_add(0xADC) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0xAE0));
        write_u32(result.wrapping_add(0xAE0) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0xBF4) as usize, 0);
        write_u32(result.wrapping_add(0xBF8) as usize, 0);
        write_u8(result.wrapping_add(0xBFC) as usize, 0);
        write_u8(result.wrapping_add(0xBFD) as usize, 0);
        write_u32(result.wrapping_add(0xC00) as usize, 0);
        write_u32(result.wrapping_add(0xC04) as usize, 0);
    }
    result
}

/// Stores 4 fields, starting at `+0x338`.
///
/// # Original (untabled)
/// - Address: `0x80B0A830` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_338_80b0a830(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_1D48usize));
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

/// Stores 4 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80B0A880` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_164_80b0a880(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4ce2e8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1D18u32))) as usize);
    let field_7f4ce2f8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1D08u32))) as usize);
    let field_7f4ce2c8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1D38u32))) as usize);
    let field_7f4ce2d8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_1D28u32))) as usize);
    write_f32(this + 0x164, field_7f4ce2f8);
    write_f32(this + 0x168, field_7f4ce2e8);
    write_f32(this + 0x16C, field_7f4ce2d8);
    write_f32(this + 0x170, field_7f4ce2c8);
    field_7f4ce2e8
}

/// Stores 3 fields, starting at `+0x170`.
///
/// # Original (untabled)
/// - Address: `0x80B0A910` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_170_80b0a910(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B3_1D84usize));
    let global_2 = read_f32(platform::rel(0x80B3_1D90usize));
    let global_3 = read_f32(platform::rel(0x80B3_1D80usize));
    let global_4 = read_f32(platform::rel(0x80B3_1D88usize));
    write_f32(this + 0x170, global_2);
    let global_5 = read_f32(platform::rel(0x80B3_1D8Cusize));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32);
    write_f32(this + 0x164, fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32)));
    global_5
}

/// Stores 3 fields, starting at `+0x170`.
///
/// # Original (untabled)
/// - Address: `0x80B0A950` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_170_80b0a950(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B3_1D84usize));
    let global_2 = read_f32(platform::rel(0x80B3_1D90usize));
    let global_3 = read_f32(platform::rel(0x80B3_1D80usize));
    let global_4 = read_f32(platform::rel(0x80B3_1D88usize));
    write_f32(this + 0x170, global_2);
    let global_5 = read_f32(platform::rel(0x80B3_1D8Cusize));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32);
    write_f32(this + 0x164, -(fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32))));
    global_5
}

/// Stores 3 fields, starting at `+0x16C`.
///
/// # Original (untabled)
/// - Address: `0x80B0A9A0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_16c_80b0a9a0(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B3_1D84usize));
    let global_2 = read_f32(platform::rel(0x80B3_1D90usize));
    let global_3 = read_f32(platform::rel(0x80B3_1D80usize));
    let global_4 = read_f32(platform::rel(0x80B3_1D88usize));
    write_f32(this + 0x16C, global_2);
    let global_5 = read_f32(platform::rel(0x80B3_1D8Cusize));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32);
    write_f32(this + 0x168, fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32)));
    global_5
}

/// Stores 3 fields, starting at `+0x16C`.
///
/// # Original (untabled)
/// - Address: `0x80B0A9E0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_16c_80b0a9e0(this: usize) -> f32 {
    let field_dc = read_f32(this + 0xDC);
    let global = read_f32(platform::rel(0x80B3_1D84usize));
    let global_2 = read_f32(platform::rel(0x80B3_1D90usize));
    let global_3 = read_f32(platform::rel(0x80B3_1D80usize));
    let global_4 = read_f32(platform::rel(0x80B3_1D88usize));
    write_f32(this + 0x16C, global_2);
    let global_5 = read_f32(platform::rel(0x80B3_1D8Cusize));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32);
    write_f32(this + 0x168, -(fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from((f64::from(global_3) * f64::from((f64::from(global) * f64::from(field_dc)) as f32)) as f32)) as f32))));
    global_5
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0AA30` (`d_enemiesNP`), 444 bytes.
pub unsafe fn step_through_80095240_80b0aa30(this: usize) -> u32 {
    let result = call1(0x8009_5240, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_9b4 = read_u32(this + 0x9B4);
        if field_9b4 != 0 {
            let result_2 = call1(0x8016_2D00, field_9b4);
            if result_2 != 0 {
                let field_4 = read_u32(this + 4);
                let result_3 = call4(platform::rel(0x8064_B900usize), result_2, (this + 0x9A8) as u32, (this + 0x9AC) as u32, (field_4 >> 8) & 1);
                if result_3 != 0 {
                    if result_3 == 1 {
                        write_u16(this + 0x994, 0);
                        let object_394 = read_u32(this + 0x394) as usize;
                        let method = read_u32(object_394 + 0x28) as usize;
                        let result_4 = call1(method, (this + 0x394) as u32);
                        let vtable = read_u32(result_4 as usize) as usize;
                        let method_9 = read_u32(vtable + 0x14) as usize;
                        let result_5 = call2(method_9, result_4, platform::rel(0x80B7_8904u32));
                        if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
                            let object_60 = read_u32(this + 0x60) as usize;
                            let method_2 = read_u32(object_60 + 0xD4) as usize;
                            call2(method_2, this as u32, platform::rel(0x80B7_8904u32));
                            return 1;
                        }
                        return 1;
                    }
                    if result_3 == 2 {
                        let field_9ac = read_u32(this + 0x9AC);
                        write_u16(this + 0x994, field_9ac as u16);
                        let object_394_2 = read_u32(this + 0x394) as usize;
                        let method_6 = read_u32(object_394_2 + 0x28) as usize;
                        let result_7 = call1(method_6, (this + 0x394) as u32);
                        let vtable_2 = read_u32(result_7 as usize) as usize;
                        let method_8 = read_u32(vtable_2 + 0x14) as usize;
                        let result_8 = call2(method_8, result_7, platform::rel(0x80B7_88C4u32));
                        if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                            let object_60_2 = read_u32(this + 0x60) as usize;
                            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
                            call2(method_3, this as u32, platform::rel(0x80B7_88C4u32));
                        }
                        return 1;
                    }
                } else {
                    let field_9ac_2 = read_u32(this + 0x9AC);
                    write_u16(this + 0x994, field_9ac_2 as u16);
                    let object_394_3 = read_u32(this + 0x394) as usize;
                    let method_5 = read_u32(object_394_3 + 0x28) as usize;
                    let result_10 = call1(method_5, (this + 0x394) as u32);
                    let vtable_3 = read_u32(result_10 as usize) as usize;
                    let method_7 = read_u32(vtable_3 + 0x14) as usize;
                    let result_11 = call2(method_7, result_10, platform::rel(0x80B7_8904u32));
                    if (0u32.wrapping_sub(result_11) | result_11) >> 31 == 0 {
                        let object_60_3 = read_u32(this + 0x60) as usize;
                        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
                        call2(method_4, this as u32, platform::rel(0x80B7_8904u32));
                        return 1;
                    }
                }
            }
        }
        chosen = 1;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0ACC0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80167b60_80b0acc0(arg3: u32) -> u32 {
    call3(0x8016_7B60, arg3.wrapping_add(0x5F8), 0, 0);
    let global = read_f32(platform::rel(0x80B3_1DA8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x5B4), arg3.wrapping_add(0x5F8), global);
    let result_3 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_3
}

/// Calls `0x80A07D40`.
///
/// # Original (untabled)
/// - Address: `0x80B0AD20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a07d40_80b0ad20(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A0_7D40usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0AD30` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80b0a8d0_80b0ad30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let method = read_u32(object_5f8 + 0x14) as usize;
    call1(method, (this + 0x5F8) as u32);
    let field_994 = u32::from(read_u16(this + 0x994));
    let chosen: u32;
    let chosen_2: f32;
    let chosen_3: f32;
    if field_994 != 0 {
        let field_9a8 = read_u32(this + 0x9A8);
        write_u32(stack, 0x4330_0000);
        let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_1DA0usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_1DA0usize) + 4)));
        write_u32(stack + 4, field_9a8 ^ 0x8000_0000);
        let field_9a4 = read_f32(this + 0x9A4);
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let field_9a0 = read_f32(this + 0x9A0);
        write_f32(this + 0xDC, (f64::from(field_9a4) * f64::from(fsubs(local_8, global))) as f32);
        if !(((f64::from(field_9a4) * f64::from(fsubs(local_8, global))) as f32) > field_9a0) {
            let field_dc = read_f32(this + 0xDC);
            let global_2 = read_f32(platform::rel(0x80B3_1DA8usize));
            write_f32(this + 0xE0, field_dc);
            if field_dc > global_2 {
                write_f32(this + 0xE0, global_2);
            }
            let method_call = platform::guest_fn!(platform::rel(0x80B0_A8D0usize), fn(u32, u32, f32, f32, f32) -> u32);
            let result_2 = method_call(this as u32, field_9a8, field_dc, fsubs(local_8, global), global as f32);
            return result_2;
        }
        write_f32(this + 0xDC, field_9a0);
        chosen = field_9a8;
        chosen_2 = fsubs(local_8, global);
        chosen_3 = global as f32;
    } else {
        let field_9a8_2 = read_u32(this + 0x9A8);
        write_u32(stack, 0x4330_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_1DA0usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_1DA0usize) + 4)));
        write_u32(stack + 4, field_9a8_2 ^ 0x8000_0000);
        let field_9a4_2 = read_f32(this + 0x9A4);
        let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let field_9a0_2 = read_f32(this + 0x9A0);
        let global_4 = read_f32(platform::rel(0x80B3_1DACusize));
        write_f32(this + 0xDC, fsubs(f64::from(field_9a0_2), f64::from((f64::from(field_9a4_2) * f64::from(fsubs(local_8_2, global_3))) as f32)));
        if (fsubs(f64::from(field_9a0_2), f64::from((f64::from(field_9a4_2) * f64::from(fsubs(local_8_2, global_3))) as f32))) < global_4 {
            write_f32(this + 0xDC, global_4);
        }
        chosen = field_9a8_2 ^ 0x8000_0000;
        chosen_2 = (f64::from(field_9a4_2) * f64::from(fsubs(local_8_2, global_3))) as f32;
        chosen_3 = fsubs(local_8_2, global_3);
    }
    let field_dc_2 = read_f32(this + 0xDC);
    let global_5 = read_f32(platform::rel(0x80B3_1DA8usize));
    write_f32(this + 0xE0, field_dc_2);
    if field_dc_2 > global_5 {
        write_f32(this + 0xE0, global_5);
    }
    let method_call = platform::guest_fn!(platform::rel(0x80B0_A8D0usize), fn(u32, u32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, chosen, field_dc_2, chosen_2, chosen_3);
    result_3
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80B0AE30` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_8008c380_80b0ae30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_1DACusize));
    write_f32(this + 0xDC, global);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0AE50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0ae50() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0AE60` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_virtual_80b0ae60(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_994 = u32::from(read_u16(this + 0x994));
    let chosen: u32;
    if field_994 < 0x28 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_ac = read_f32(this + 0xAC);
        let field_7f4916d8 = read_f32(((field_348 << 3).wrapping_add(platform::rel(0x80B6_E928u32))) as usize);
        let field_7f4916d4 = read_f32(((field_348 << 3).wrapping_add(platform::rel(0x80B6_E92Cu32))) as usize);
        let global = read_f32(platform::rel(0x80B3_1DB0usize));
        write_f32(stack, fadds(f64::from(field_ac), f64::from(field_7f4916d8)));
        let field_b0 = read_f32(this + 0xB0);
        write_f32(stack + 8, global);
        write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_7f4916d4)));
        let object_9b8 = read_u32(this + 0x9B8) as usize;
        let method_2 = read_u32(object_9b8 + 0xA0) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x9B8) as u32, platform::rel(0x80B6_7884u32), 0, stack as u32, 0, 0, fadds(f64::from(field_b0), f64::from(field_7f4916d4)), field_b0);
        let object_ae0 = read_u32(this + 0xAE0) as usize;
        let method = read_u32(object_ae0 + 0xA0) as usize;
        let result_2 = call6(method, (this + 0xAE0) as u32, platform::rel(0x80B6_7898u32), 0, stack as u32, 0, 0);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80B0AF30` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_8008c380_80b0af30(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x998, (field_4 >> 4) & 0xF);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0AF50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0af50() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B0AFB0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80b0afb0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_8888u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0AFD0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80b0afd0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_8904u32));
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0B1A0` (`d_enemiesNP`), 680 bytes.
pub unsafe fn step_through_8015f7c0_80b0b1a0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_7B5Cusize));
    let global_2 = read_u32(platform::rel(0x80B6_7B60usize));
    let global_3 = read_u32(platform::rel(0x80B6_7B64usize));
    let global_4 = read_u32(platform::rel(0x80B6_7B68usize));
    let global_5 = read_u32(platform::rel(0x80B6_7B6Cusize));
    let global_6 = read_u32(platform::rel(0x80B6_7B70usize));
    let global_7 = read_u32(platform::rel(0x80B6_7B74usize));
    let global_8 = read_u32(platform::rel(0x80B6_7B78usize));
    let global_9 = read_u32(platform::rel(0x80B6_7B7Cusize));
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
    method_call(platform::rel(0x80B7_8888u32), platform::rel(0x80B6_7BC8u32), platform::rel(0x80B6_7B74u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8888usize), platform::rel(0x80B6_7C68u32));
    write_u32(platform::rel(0x80B7_8894usize), local_68);
    write_u32(platform::rel(0x80B7_8898usize), local_6c);
    write_u32(platform::rel(0x80B7_889Cusize), local_70);
    write_u32(platform::rel(0x80B7_88A0usize), local_5c);
    write_u32(platform::rel(0x80B7_88A4usize), local_60);
    write_u32(platform::rel(0x80B7_88A8usize), local_64);
    write_u32(platform::rel(0x80B7_88ACusize), local_50);
    write_u32(platform::rel(0x80B7_88B0usize), local_54);
    write_u32(platform::rel(0x80B7_88B4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8888u32), platform::rel(0x80B0_B450u32), platform::rel(0x80B7_8878u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B6_7B80usize));
    let global_11 = read_u32(platform::rel(0x80B6_7B84usize));
    let global_12 = read_u32(platform::rel(0x80B6_7B88usize));
    let global_13 = read_u32(platform::rel(0x80B6_7B8Cusize));
    let global_14 = read_u32(platform::rel(0x80B6_7B90usize));
    let global_15 = read_u32(platform::rel(0x80B6_7B94usize));
    let global_16 = read_u32(platform::rel(0x80B6_7B98usize));
    let global_17 = read_u32(platform::rel(0x80B6_7B9Cusize));
    let global_18 = read_u32(platform::rel(0x80B6_7BA0usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_B520usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B6_7B98u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_88C4u32), platform::rel(0x80B6_7BECu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_88D0usize), local_44);
    write_u32(platform::rel(0x80B7_88D4usize), local_48);
    write_u32(platform::rel(0x80B7_88D8usize), local_4c);
    write_u32(platform::rel(0x80B7_88DCusize), local_38);
    write_u32(platform::rel(0x80B7_88E0usize), local_3c);
    write_u32(platform::rel(0x80B7_88E4usize), local_40);
    write_u32(platform::rel(0x80B7_88E8usize), local_2c);
    write_u32(platform::rel(0x80B7_88ECusize), local_30);
    write_u32(platform::rel(0x80B7_88F0usize), local_34);
    write_u32(platform::rel(0x80B7_88C4usize), platform::rel(0x80B6_7C34u32));
    write_u32(platform::rel(0x80B7_88F4usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_88C4u32), platform::rel(0x80B0_B4B0u32), platform::rel(0x80B7_88B8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B6_7BA4usize));
    let global_20 = read_u32(platform::rel(0x80B6_7BA8usize));
    let global_21 = read_u32(platform::rel(0x80B6_7BACusize));
    let global_22 = read_u32(platform::rel(0x80B6_7BB0usize));
    let global_23 = read_u32(platform::rel(0x80B6_7BB4usize));
    let global_24 = read_u32(platform::rel(0x80B6_7BB8usize));
    let global_25 = read_u32(platform::rel(0x80B6_7BBCusize));
    let global_26 = read_u32(platform::rel(0x80B6_7BC0usize));
    let global_27 = read_u32(platform::rel(0x80B6_7BC4usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_B510usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B6_7BBCu32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_8904u32), platform::rel(0x80B6_7C10u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8910usize), local_20);
    write_u32(platform::rel(0x80B7_8914usize), local_24);
    write_u32(platform::rel(0x80B7_8918usize), local_28);
    write_u32(platform::rel(0x80B7_891Cusize), local_14);
    write_u32(platform::rel(0x80B7_8920usize), local_18);
    write_u32(platform::rel(0x80B7_8924usize), local_1c);
    write_u32(platform::rel(0x80B7_8928usize), local_8);
    write_u32(platform::rel(0x80B7_892Cusize), local_c);
    write_u32(platform::rel(0x80B7_8930usize), local_10);
    write_u32(platform::rel(0x80B7_8904usize), platform::rel(0x80B6_7C34u32));
    write_u32(platform::rel(0x80B7_8934usize), result_6);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_8904u32), platform::rel(0x80B0_B4B0u32), platform::rel(0x80B7_88F8u32), local_c, local_8, local_1c, local_18, local_14);
    result_8
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0B530` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b0b610_80b0b530(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B0_B610usize), field_30);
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
/// - Address: `0x80B0B780` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b0b780(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80B0B860` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_2_80b0b860() -> u32 {
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0B870` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80b0b870(arg3: u32, arg4: u32) {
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
/// - Address: `0x80B0B8D0` (`d_enemiesNP`), 392 bytes.
pub unsafe fn create_80b0b8d0() -> u32 {
    let result = call1(0x8016_28C0, 0x9E8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_8048u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B6_8048u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_9CD0, result.wrapping_add(0x588));
        call1(0x8016_9CD0, result.wrapping_add(0x5C8));
        call1(0x8016_8D10, result.wrapping_add(0x608));
        write_u32(result.wrapping_add(0x608) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x640));
        write_u32(result.wrapping_add(0x640) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x678));
        write_u32(result.wrapping_add(0x678) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x6B0) as usize, 0);
        write_u32(result.wrapping_add(0x6B4) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x6B8) as usize, 0);
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x6C0));
        write_u32(result.wrapping_add(0x6B4) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x6DC) as usize, 0);
        write_u32(result.wrapping_add(0x6E0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x6E4) as usize, 0);
        write_u32(result.wrapping_add(0x6E8) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x6EC));
        write_u32(result.wrapping_add(0x6E0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x708) as usize, 0);
        write_u32(result.wrapping_add(0x70C) as usize, 0);
        write_u32(result.wrapping_add(0x710) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x714) as usize, 0);
        write_u32(result.wrapping_add(0x718) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x71C));
        write_u32(result.wrapping_add(0x710) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x738) as usize, 0);
        call1(0x8016_8D10, result.wrapping_add(0x73C));
        write_u32(result.wrapping_add(0x73C) as usize, platform::rel(0x80B3_54B8u32));
        call1(0x8016_8D10, result.wrapping_add(0x774));
        write_u32(result.wrapping_add(0x774) as usize, platform::rel(0x80B3_54B8u32));
        call1(0x802D_7AA0, result.wrapping_add(0x7AC));
        write_u32(result.wrapping_add(0x7AC) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x8C0) as usize, 0);
        write_u32(result.wrapping_add(0x8C4) as usize, 0);
        write_u8(result.wrapping_add(0x8C8) as usize, 0);
        write_u8(result.wrapping_add(0x8C9) as usize, 0);
        write_u32(result.wrapping_add(0x8CC) as usize, 0);
        write_u32(result.wrapping_add(0x8D0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x8D4));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80B0BA60` (`d_enemiesNP`), 392 bytes.
pub unsafe fn create_80b0ba60() -> u32 {
    let result = call1(0x8016_28C0, 0x9E8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_8048u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B6_8048u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_9CD0, result.wrapping_add(0x588));
        call1(0x8016_9CD0, result.wrapping_add(0x5C8));
        call1(0x8016_8D10, result.wrapping_add(0x608));
        write_u32(result.wrapping_add(0x608) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x640));
        write_u32(result.wrapping_add(0x640) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x8016_8D10, result.wrapping_add(0x678));
        write_u32(result.wrapping_add(0x678) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x6B0) as usize, 0);
        write_u32(result.wrapping_add(0x6B4) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x6B8) as usize, 0);
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x6C0));
        write_u32(result.wrapping_add(0x6B4) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x6DC) as usize, 0);
        write_u32(result.wrapping_add(0x6E0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x6E4) as usize, 0);
        write_u32(result.wrapping_add(0x6E8) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x6EC));
        write_u32(result.wrapping_add(0x6E0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x708) as usize, 0);
        write_u32(result.wrapping_add(0x70C) as usize, 0);
        write_u32(result.wrapping_add(0x710) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x714) as usize, 0);
        write_u32(result.wrapping_add(0x718) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x71C));
        write_u32(result.wrapping_add(0x710) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x738) as usize, 0);
        call1(0x8016_8D10, result.wrapping_add(0x73C));
        write_u32(result.wrapping_add(0x73C) as usize, platform::rel(0x80B3_54B8u32));
        call1(0x8016_8D10, result.wrapping_add(0x774));
        write_u32(result.wrapping_add(0x774) as usize, platform::rel(0x80B3_54B8u32));
        call1(0x802D_7AA0, result.wrapping_add(0x7AC));
        write_u32(result.wrapping_add(0x7AC) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x8C0) as usize, 0);
        write_u32(result.wrapping_add(0x8C4) as usize, 0);
        write_u8(result.wrapping_add(0x8C8) as usize, 0);
        write_u8(result.wrapping_add(0x8C9) as usize, 0);
        write_u32(result.wrapping_add(0x8CC) as usize, 0);
        write_u32(result.wrapping_add(0x8D0) as usize, 0);
        call1(0x8008_C200, result.wrapping_add(0x8D4));
    }
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0BE80` (`d_enemiesNP`), 456 bytes.
pub unsafe fn step_through_80b0c540_80b0be80(this: usize) -> u32 {
    let field_9c0 = read_u32(this + 0x9C0);
    if field_9c0 != 0 {
        write_u32(this + 0x9C0, field_9c0.wrapping_sub(1));
    }
    let field_9e2 = u32::from(read_u16(this + 0x9E2));
    if field_9e2 != 0 {
        write_u16(this + 0x9E2, field_9e2.wrapping_sub(1) as u16);
    }
    let field_9c4 = read_u32(this + 0x9C4);
    if field_9c4 != 0 {
        write_u32(this + 0x9C4, field_9c4.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x10) as usize;
    call2(method_3, (this + 0x394) as u32, field_9c4);
    let object_548 = read_u32(this + 0x548) as usize;
    let method_2 = read_u32(object_548 + 0x1C) as usize;
    call1(method_2, (this + 0x548) as u32);
    let object_710 = read_u32(this + 0x710) as usize;
    let method_4 = read_u32(object_710 + 0x14) as usize;
    call1(method_4, (this + 0x710) as u32);
    call1(platform::rel(0x80B0_C540usize), this as u32);
    let field_9d0 = read_u32(this + 0x9D0);
    if field_9d0 == 0 {
        let global = read_f32(platform::rel(0x80B3_1DD4usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
    }
    let field_dc = read_f32(this + 0xDC);
    let global_2 = read_f32(platform::rel(0x80B3_1E40usize));
    let field_e0 = read_f32(this + 0xE0);
    let field_988 = read_f32(this + 0x988);
    let field_ac = read_f32(this + 0xAC);
    let field_98c = read_f32(this + 0x98C);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x980, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x984, (f64::from(global_2) * f64::from(field_e0)) as f32);
    write_f32(this + 0x978, fsubs(f64::from(field_988), f64::from(field_ac)));
    write_f32(this + 0x97C, fsubs(f64::from(field_98c), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(field_988), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from(field_98c), f64::from(field_b0)));
    write_f32(this + 0x16C, (f64::from(global_2) * f64::from(field_dc)) as f32);
    write_f32(this + 0x170, (f64::from(global_2) * f64::from(field_e0)) as f32);
    let method_call = platform::guest_fn!(platform::rel(0x80B0_D1B0usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_98c, fsubs(f64::from(field_988), f64::from(field_ac)), (f64::from(global_2) * f64::from(field_e0)) as f32, (f64::from(global_2) * f64::from(field_dc)) as f32);
    let field_9d8 = read_u32(this + 0x9D8);
    if field_9d8 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x28) as usize;
        let result_7 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_7 as usize) as usize;
        let method_5 = read_u32(vtable + 0x14) as usize;
        let result_8 = call2(method_5, result_7, platform::rel(0x80B7_8988u32));
        if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_3 + 0x28) as usize;
            let result_9 = call1(method_7, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_9 as usize) as usize;
            let method_6 = read_u32(vtable_2 + 0x14) as usize;
            let result_10 = call2(method_6, result_9, platform::rel(0x80B7_89C8u32));
            if (0u32.wrapping_sub(result_10) | result_10) >> 31 == 0 {
                call2(0x8006_4F50, this as u32, 0);
            }
        }
    }
    call1(0x8008_C2C0, (this + 0x8D4) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0C050` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80b0c050(this: usize) -> u32 {
    let object_588 = read_u32(this + 0x588) as usize;
    let method_3 = read_u32(object_588 + 0x14) as usize;
    call1(method_3, (this + 0x588) as u32);
    let field_9c8 = read_u32(this + 0x9C8);
    if field_9c8 != 0 {
        let object_5c8 = read_u32(this + 0x5C8) as usize;
        let method_2 = read_u32(object_5c8 + 0x14) as usize;
        call1(method_2, (this + 0x5C8) as u32);
    }
    let field_38f = u32::from(read_u8(this + 0x38F));
    if field_38f == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x14) as usize;
        call1(method, (this + 0x548) as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0C130` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80b0c130(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80B0C220` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80b0c220(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80B0C2A0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80b0c2a0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
