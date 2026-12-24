//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Calls `0x800962A0`.
///
/// # Original (untabled)
/// - Address: `0x80A4DEA0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_800962a0_80a4dea0(arg3: u32) -> u32 {
    let result = call2(0x8009_62A0, arg3, arg3.wrapping_add(0xAC));
    result
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A4DEB0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a4deb0(this: usize) {
    write_u32(this + 0x6A8, 3);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4DEC0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800283d0_80a4dec0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4DF20` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a4e110_80a4df20() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_3A38usize));
    let global_2 = read_u32(platform::rel(0x80B4_3A3Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_3A40usize));
    let global_4 = read_u32(platform::rel(0x80B4_3A44usize));
    let global_5 = read_u32(platform::rel(0x80B4_3A48usize));
    let global_6 = read_u32(platform::rel(0x80B4_3A4Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_3A50usize));
    let global_8 = read_u32(platform::rel(0x80B4_3A54usize));
    let global_9 = read_u32(platform::rel(0x80B4_3A58usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_E110usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_3A50u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_126Cu32), platform::rel(0x80B4_3A5Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1278usize), local_20);
    write_u32(platform::rel(0x80B7_127Cusize), local_24);
    write_u32(platform::rel(0x80B7_1280usize), local_28);
    write_u32(platform::rel(0x80B7_1284usize), local_14);
    write_u32(platform::rel(0x80B7_1288usize), local_18);
    write_u32(platform::rel(0x80B7_128Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1290usize), local_8);
    write_u32(platform::rel(0x80B7_1294usize), local_c);
    write_u32(platform::rel(0x80B7_1298usize), local_10);
    write_u32(platform::rel(0x80B7_126Cusize), platform::rel(0x80B4_3A84u32));
    write_u32(platform::rel(0x80B7_129Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_126Cu32), platform::rel(0x80A4_E0B0u32), platform::rel(0x80B7_1260u32), platform::rel(0x80B4_3A84u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A4E050` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a4e050(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4E120` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4e200_80a4e120(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_E200usize), field_30);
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
/// - Address: `0x80A4E370` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4e370(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4E450` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80028490_80a4e450(this: usize) -> u32 {
    call1(0x8002_8490, this as u32);
    let global = read_f32(platform::rel(0x80B2_CB3Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CB38usize));
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global);
    write_u16(this + 0x104, 0xC000);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global_2);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(platform::rel(0x80B2_CB40usize));
    let global_4 = read_f32(0x802E_E514);
    let global_5 = read_f32(platform::rel(0x80B2_CB44usize));
    let global_6 = read_f32(0x802E_E510);
    write_f32(this + 0x620, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(this + 0x61C, fadds(f64::from(global_5), f64::from(global_6)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, global_5, fadds(f64::from(global_3), f64::from(global_4)), global_3);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4E510` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a4e510(this: usize) -> u32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let field_5f4 = read_f32(this + 0x5F4);
    let global = read_f32(platform::rel(0x80B2_CB44usize));
    let global_2 = read_f32(platform::rel(0x80B2_CB48usize));
    let chosen: u32;
    let chosen_2: f32;
    if fsubs(f64::from(field_5f4), f64::from(global)) < fadds(f64::from(global_2), f64::from(field_6c8)) {
        chosen = 1;
        chosen_2 = fadds(f64::from(global_2), f64::from(field_6c8));
    } else {
        chosen = 0;
        chosen_2 = fsubs(f64::from(field_5f4), f64::from(global));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CB44usize));
    let global_4 = read_f32(platform::rel(0x80B2_CB4Cusize));
    let field_5f8 = read_f32(this + 0x5F8);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x170, global_3);
    write_f32(this + 0x168, fsubs(f64::from(field_5f8), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2)))) as f32), f64::from(field_ac)));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CB3Cusize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CB30u32), global_3, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2)))) as f32), f64::from(field_ac)), (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs())) as f32, fsubs(f64::from(field_5f8), f64::from(field_b0)), (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs(), (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs(), fadds(f64::from(global_2), f64::from(field_6c8)));
        return result;
    }
    let chosen_3: f32;
    if fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_ac))), f64::from(global_3)) < fadds(f64::from(global_2), f64::from(field_6c8)) {
        chosen_3 = fadds(f64::from(global_2), f64::from(field_6c8));
    } else {
        chosen_3 = fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_ac))), f64::from(global_3));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CB44usize));
    let global_7 = read_f32(platform::rel(0x80B2_CB4Cusize));
    let field_5f8_2 = read_f32(this + 0x5F8);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x628, global_6);
    write_f32(this + 0x61C, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3)))) as f32), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)));
    write_f32(this + 0x624, (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CB30u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs())) as f32, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3)))) as f32, global_7, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)), field_5f8_2, (fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs(), fadds(f64::from(global_2), f64::from(field_6c8)));
    result_2
}

/// Calls `0x80064740`.
///
/// # Original (untabled)
/// - Address: `0x80A4E620` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_80064740_80a4e620(arg3: u32) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4740, arg3, stack as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 1;
    } else {
        let local_8 = read_f32(stack);
        let global = read_f32(platform::rel(0x80B2_CB50usize));
        let chosen_2: u32;
        if local_8 < global {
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
/// - Address: `0x80A4E680` (`d_enemiesNP`), 16 bytes.
pub unsafe fn get_348_80a4e680(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    (field_348 ^ 1) << 1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4E690` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_8015f4f0_80a4e690(this: usize) -> u32 {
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
/// - Address: `0x80A4E6D0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b8700_80a4e6d0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CB5Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CB54usize));
    let field_5d0 = read_f32(this + 0x5D0);
    let field_6c8 = read_f32(this + 0x6C8);
    let global_3 = read_f32(platform::rel(0x80B2_CB58usize));
    let global_4 = read_f32(0x8035_8B78);
    let global_5 = read_f32(0x8035_8B7C);
    let global_6 = read_f32(platform::rel(0x80B2_CB48usize));
    write_u32(stack + 0x1C, 0);
    let global_7 = read_f32(platform::rel(0x80B2_CB4Cusize));
    write_u32(stack + 0x20, 0);
    let global_8 = read_f32(platform::rel(0x80B2_CB60usize));
    write_u32(stack + 0x24, 0);
    let global_9 = read_f32(platform::rel(0x80B2_CB3Cusize));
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
    write_f32(stack + 0xC, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x10, (f64::from(global_6) / f64::from(global_5)) as f32);
    write_f32(stack + 0x14, global);
    write_f32(stack, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs());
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CB30u32), (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32, fsubs(f64::from(field_b0), f64::from(global_8)), global_8, global, (f64::from(global_6) / f64::from(global_5)) as f32, field_b4, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs(), fadds(f64::from(global_3), f64::from(field_6c8)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A4E830` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a4e830(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A4E8C0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn call_80028d90_80a4e8c0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_CB3Cusize));
    write_u16(this + 0x6B4, 0);
    write_u16(this + 0x6B6, 0);
    write_u16(this + 0x6B8, 0);
    write_u16(this + 0x6BA, 0);
    write_u16(this + 0x6BC, 0);
    write_u16(this + 0x6BE, 0);
    write_u16(this + 0x6C0, 0);
    write_u16(this + 0x6C2, 0);
    write_u16(this + 0x6C4, 0);
    let method_call = platform::guest_fn!(0x8002_8D90, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    write_u16(this + 0x102, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A4E930` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4e930() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4E940` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80162d00_80a4e940(this: usize) -> u32 {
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
            call3(0x8015_F4F0, (this + 0x102) as u32, 0x4000, 0x1000);
            call3(0x8015_F4F0, (this + 0x6B4) as u32, 0x1000, 0x200);
            call3(0x8015_F4F0, (this + 0x6BE) as u32, 0x5800, 0xC00);
            let field_dc = read_f32(this + 0xDC);
            let global = read_f32(platform::rel(0x80B2_CB64usize));
            let global_2 = read_f32(platform::rel(0x80B2_CB68usize));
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

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A4EA30` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a4ea30(this: usize) {
    write_u32(this + 0x6A8, 2);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4EA40` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800283d0_80a4ea40(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4EAA0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a4ec90_80a4eaa0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_3DF0usize));
    let global_2 = read_u32(platform::rel(0x80B4_3DF4usize));
    let global_3 = read_u32(platform::rel(0x80B4_3DF8usize));
    let global_4 = read_u32(platform::rel(0x80B4_3DFCusize));
    let global_5 = read_u32(platform::rel(0x80B4_3E00usize));
    let global_6 = read_u32(platform::rel(0x80B4_3E04usize));
    let global_7 = read_u32(platform::rel(0x80B4_3E08usize));
    let global_8 = read_u32(platform::rel(0x80B4_3E0Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_3E10usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_EC90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_3E08u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_12ACu32), platform::rel(0x80B4_3E14u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_12B8usize), local_20);
    write_u32(platform::rel(0x80B7_12BCusize), local_24);
    write_u32(platform::rel(0x80B7_12C0usize), local_28);
    write_u32(platform::rel(0x80B7_12C4usize), local_14);
    write_u32(platform::rel(0x80B7_12C8usize), local_18);
    write_u32(platform::rel(0x80B7_12CCusize), local_1c);
    write_u32(platform::rel(0x80B7_12D0usize), local_8);
    write_u32(platform::rel(0x80B7_12D4usize), local_c);
    write_u32(platform::rel(0x80B7_12D8usize), local_10);
    write_u32(platform::rel(0x80B7_12ACusize), platform::rel(0x80B4_3E3Cu32));
    write_u32(platform::rel(0x80B7_12DCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_12ACu32), platform::rel(0x80A4_EC30u32), platform::rel(0x80B7_12A0u32), platform::rel(0x80B4_3E3Cu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A4EBD0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a4ebd0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4ECA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4ed80_80a4eca0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_ED80usize), field_30);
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
/// - Address: `0x80A4EEF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4eef0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4EFD0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80028490_80a4efd0(this: usize) -> u32 {
    call1(0x8002_8490, this as u32);
    let global = read_f32(platform::rel(0x80B2_CB78usize));
    let global_2 = read_f32(platform::rel(0x80B2_CB7Cusize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_u16(this + 0x104, 0);
    write_u16(this + 0x75A, 0);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(0x802E_E510);
    let global_4 = read_f32(0x802E_E514);
    write_f32(this + 0x61C, global_3);
    write_f32(this + 0x620, global_4);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, global_4);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4F080` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a4f080(this: usize) -> u32 {
    let field_6cc = read_f32(this + 0x6CC);
    let field_5f8 = read_f32(this + 0x5F8);
    let global = read_f32(platform::rel(0x80B2_CB84usize));
    let global_2 = read_f32(platform::rel(0x80B2_CB80usize));
    let chosen: u32;
    let chosen_2: f32;
    if fsubs(f64::from(field_5f8), f64::from(global)) < fadds(f64::from(global_2), f64::from(field_6cc)) {
        chosen = 1;
        chosen_2 = fadds(f64::from(global_2), f64::from(field_6cc));
    } else {
        chosen = 0;
        chosen_2 = fsubs(f64::from(field_5f8), f64::from(global));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CB84usize));
    let global_4 = read_f32(platform::rel(0x80B2_CB88usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_5f4 = read_f32(this + 0x5F4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x164, fsubs(f64::from(field_5f4), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2)))) as f32), f64::from(field_b0)));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CB78usize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CB70u32), global_3, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs())) as f32, field_b0, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2)))) as f32), f64::from(field_b0)), global_4, (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs(), fadds(f64::from(global_2), f64::from(field_6cc)));
        return result;
    }
    let chosen_3: f32;
    if fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_b0))), f64::from(global_3)) < fadds(f64::from(global_2), f64::from(field_6cc)) {
        chosen_3 = fadds(f64::from(global_2), f64::from(field_6cc));
    } else {
        chosen_3 = fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_b0))), f64::from(global_3));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CB84usize));
    let global_7 = read_f32(platform::rel(0x80B2_CB88usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5f4_2 = read_f32(this + 0x5F4);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x624, global_6);
    write_f32(this + 0x61C, fsubs(f64::from(field_5f4_2), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)));
    write_f32(this + 0x628, (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CB70u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs())) as f32, field_5f4_2, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)), (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32, global_7, (fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs(), fadds(f64::from(global_2), f64::from(field_6cc)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4F2F0` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_800b8700_80a4f2f0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CB80usize));
    let global_2 = read_f32(platform::rel(0x80B2_CB94usize));
    let field_6cc = read_f32(this + 0x6CC);
    let field_5d4 = read_f32(this + 0x5D4);
    let global_3 = read_f32(0x8035_8B6C);
    let global_4 = read_f32(0x8035_8B70);
    let global_5 = read_f32(platform::rel(0x80B2_CB98usize));
    write_u32(stack + 0x1C, 0);
    let global_6 = read_f32(platform::rel(0x80B2_CB78usize));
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
    write_f32(stack + 0xC, (f64::from(global) / f64::from(global_3)) as f32);
    write_f32(stack + 0x10, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x14, global_5);
    write_f32(stack, field_ac);
    write_f32(stack + 4, fadds(f64::from(global), f64::from(field_6cc)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fadds(f64::from(global), f64::from(field_6cc)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, (f64::from(global) / f64::from(global_3)) as f32);
    write_f32(stack + 0x2C, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs());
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CB70u32), global_5, field_ac, field_b4, (f64::from(global) / f64::from(global_3)) as f32, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs(), fadds(f64::from(global), f64::from(field_6cc)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4F430` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8015f4f0_80a4f430(this: usize) -> u32 {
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
        let result_3 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xAF0, 0xC0);
        return result_3;
    }
    if field_748 == 3 {
        let result_4 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0xFFFF_F254, 0xC0);
        return result_4;
    }
    let result_5 = call3(0x8015_F4F0, (this + 0x6C0) as u32, 0, 0xC0);
    result_5
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A4F490` (`d_enemiesNP`), 32 bytes.
pub unsafe fn test_state_80a4f490(this: usize) -> u32 {
    let field_748 = read_u32(this + 0x748);
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_748 != 0 {
        if field_748 != 2 {
            return field_348;
        }
    }
    field_348 | 2
}

/// Calls `0x80028D90`.
///
/// # Original (untabled)
/// - Address: `0x80A4F540` (`d_enemiesNP`), 92 bytes.
pub unsafe fn call_80028d90_80a4f540(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_CB78usize));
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
/// - Address: `0x80A4F5A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a4f5a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4F5B0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80162d00_80a4f5b0(this: usize) -> u32 {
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
            let field_7f4d3464 = read_u16((((((u32::from(field_ac >= field_ac_2)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_add(platform::rel(0x80B2_CB9Cu32))) as usize) as i16 as u32;
            let method_call = platform::guest_fn!(0x8015_F4F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x102) as u32, field_7f4d3464, 0x2000, field_ac);
            call5(0x8015_F200, (this + 0x75A) as u32, 0x3400, 2, 0x1000, 0x100);
            let field_dc = read_f32(this + 0xDC);
            let field_75a = read_u16(this + 0x75A) as i16 as u32;
            let global = read_f32(platform::rel(0x80B2_CBA0usize));
            let global_2 = read_f32(platform::rel(0x80B2_CBA4usize));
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

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80A4F6D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80096240_80a4f6d0(arg3: u32) -> u32 {
    let result = call2(0x8009_6240, arg3, arg3.wrapping_add(0xAC));
    result
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A4F6E0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a4f6e0(this: usize) {
    write_u32(this + 0x6A8, 0);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4F6F0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800283d0_80a4f6f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4F750` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a4f940_80a4f750() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_41A8usize));
    let global_2 = read_u32(platform::rel(0x80B4_41ACusize));
    let global_3 = read_u32(platform::rel(0x80B4_41B0usize));
    let global_4 = read_u32(platform::rel(0x80B4_41B4usize));
    let global_5 = read_u32(platform::rel(0x80B4_41B8usize));
    let global_6 = read_u32(platform::rel(0x80B4_41BCusize));
    let global_7 = read_u32(platform::rel(0x80B4_41C0usize));
    let global_8 = read_u32(platform::rel(0x80B4_41C4usize));
    let global_9 = read_u32(platform::rel(0x80B4_41C8usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A4_F940usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_41C0u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_12ECu32), platform::rel(0x80B4_41CCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_12F8usize), local_20);
    write_u32(platform::rel(0x80B7_12FCusize), local_24);
    write_u32(platform::rel(0x80B7_1300usize), local_28);
    write_u32(platform::rel(0x80B7_1304usize), local_14);
    write_u32(platform::rel(0x80B7_1308usize), local_18);
    write_u32(platform::rel(0x80B7_130Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1310usize), local_8);
    write_u32(platform::rel(0x80B7_1314usize), local_c);
    write_u32(platform::rel(0x80B7_1318usize), local_10);
    write_u32(platform::rel(0x80B7_12ECusize), platform::rel(0x80B4_41F0u32));
    write_u32(platform::rel(0x80B7_131Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_12ECu32), platform::rel(0x80A4_F8E0u32), platform::rel(0x80B7_12E0u32), platform::rel(0x80B4_41F0u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A4F880` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a4f880(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A4F950` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a4fa30_80a4f950(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A4_FA30usize), field_30);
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
/// - Address: `0x80A4FBA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a4fba0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4FCE0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_8002be40_80a4fce0(this: usize) -> u32 {
    call1(0x8002_BE40, this as u32);
    let global = read_f32(platform::rel(0x80B2_CBB0usize));
    let global_2 = read_f32(platform::rel(0x80B2_CBB4usize));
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
    let global_4 = read_f32(platform::rel(0x80B2_CBB4usize));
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
/// - Address: `0x80A4FDA0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a4fda0(this: usize) -> u32 {
    let field_6cc = read_f32(this + 0x6CC);
    let field_5f8 = read_f32(this + 0x5F8);
    let global = read_f32(platform::rel(0x80B2_CBBCusize));
    let global_2 = read_f32(platform::rel(0x80B2_CBB8usize));
    let chosen: u32;
    let chosen_2: f32;
    if fadds(f64::from(global), f64::from(field_5f8)) > fsubs(f64::from(field_6cc), f64::from(global_2)) {
        chosen = 1;
        chosen_2 = fsubs(f64::from(field_6cc), f64::from(global_2));
    } else {
        chosen = 0;
        chosen_2 = fadds(f64::from(global), f64::from(field_5f8));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CBBCusize));
    let global_4 = read_f32(platform::rel(0x80B2_CBC0usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_5f4 = read_f32(this + 0x5F4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x164, fsubs(f64::from(field_5f4), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_b0)));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CBB0usize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CBA8u32), global_3, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs())) as f32, field_b0, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_b0)), global_4, (fsubs(f64::from(fsubs(f64::from(field_5f8), f64::from(global))), f64::from(chosen_2))).abs(), fsubs(f64::from(field_6cc), f64::from(global_2)));
        return result;
    }
    let chosen_3: f32;
    if fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_b0), f64::from(global_3)))) > fsubs(f64::from(field_6cc), f64::from(global_2)) {
        chosen_3 = fsubs(f64::from(field_6cc), f64::from(global_2));
    } else {
        chosen_3 = fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_b0), f64::from(global_3))));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CBBCusize));
    let global_7 = read_f32(platform::rel(0x80B2_CBC0usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5f4_2 = read_f32(this + 0x5F4);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x624, global_6);
    write_f32(this + 0x61C, fsubs(f64::from(field_5f4_2), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)));
    write_f32(this + 0x628, (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CBA8u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32, field_5f4_2, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)), (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32, global_7, (fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_b0), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs(), fsubs(f64::from(field_6cc), f64::from(global_2)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A4FEB0` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_800b8700_80a4feb0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CBC4usize));
    let global_2 = read_f32(platform::rel(0x80B2_CBB8usize));
    let field_5d4 = read_f32(this + 0x5D4);
    let field_6cc = read_f32(this + 0x6CC);
    let global_3 = read_f32(0x8035_8B6C);
    let global_4 = read_f32(platform::rel(0x80B2_CBC8usize));
    let global_5 = read_f32(0x8035_8B70);
    write_u32(stack + 0x1C, 0);
    let global_6 = read_f32(platform::rel(0x80B2_CBB0usize));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CBA8u32), global_4, field_ac, field_b4, (f64::from(global_2) / f64::from(global_3)) as f32, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6cc), f64::from(global_2))), f64::from(fsubs(f64::from(field_5d4), f64::from(global))))) / f64::from(global_5)) as f32).abs(), fsubs(f64::from(field_5d4), f64::from(global)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A4FFF0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a4fff0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A50080` (`d_enemiesNP`), 44 bytes.
pub unsafe fn reset_6b4_80a50080(this: usize) {
    write_u16(this + 0x6B4, 0);
    write_u16(this + 0x6B6, 0);
    write_u16(this + 0x6B8, 0);
    write_u16(this + 0x6BA, 0);
    write_u16(this + 0x6BC, 0);
    write_u16(this + 0x6BE, 0);
    write_u16(this + 0x6C0, 0);
    write_u16(this + 0x6C2, 0);
    write_u16(this + 0x6C4, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A500B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a500b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A500C0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80162d00_80a500c0(this: usize) -> u32 {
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
            let field_7f4d3434 = read_u16((((((u32::from(field_ac >= field_ac_2)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_add(platform::rel(0x80B2_CBCCu32))) as usize) as i16 as u32;
            let method_call = platform::guest_fn!(0x8015_F4F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x102) as u32, field_7f4d3434, 0x2000, field_ac);
            call5(0x8015_F200, (this + 0x6E0) as u32, 0x3000, 2, 0x1000, 0x100);
            let field_dc = read_f32(this + 0xDC);
            let field_6e0 = read_u16(this + 0x6E0) as i16 as u32;
            let global = read_f32(platform::rel(0x80B2_CBD0usize));
            let global_2 = read_f32(platform::rel(0x80B2_CBD4usize));
            write_u16(this + 0x6B4, field_6e0 as u16);
            write_u16(this + 0x6BA, (0u32.wrapping_sub((field_6e0 as i32 >> 1) as u32)) as u16);
            write_u16(this + 0x6BC, (0u32.wrapping_sub((field_6e0 as i32 >> 2) as u32)) as u16);
            write_u16(this + 0x6BE, 0u32.wrapping_sub(field_6e0) as u16);
            write_u16(this + 0x6C0, (0u32.wrapping_sub((field_6e0 as i32 >> 1) as u32)) as u16);
            let chosen_3: f32;
            if fsubs(f64::from(field_dc), f64::from(global)) < global_2 {
                chosen_3 = global_2;
            } else {
                chosen_3 = fsubs(f64::from(field_dc), f64::from(global));
            }
            write_f32(this + 0xDC, chosen_3);
            write_f32(this + 0xE0, chosen_3);
            write_f32(this + 0xE4, chosen_3);
            chosen_2 = 0u32.wrapping_sub(field_6e0);
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A501E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a501e0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A501F0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a501f0(this: usize) {
    write_u32(this + 0x6A8, 1);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50200` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c260_80a50200(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x600), 0xFFFF_FFFF);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A502A0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a50490_80a502a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_4578usize));
    let global_2 = read_u32(platform::rel(0x80B4_457Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_4580usize));
    let global_4 = read_u32(platform::rel(0x80B4_4584usize));
    let global_5 = read_u32(platform::rel(0x80B4_4588usize));
    let global_6 = read_u32(platform::rel(0x80B4_458Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_4590usize));
    let global_8 = read_u32(platform::rel(0x80B4_4594usize));
    let global_9 = read_u32(platform::rel(0x80B4_4598usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_0490usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_4590u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_132Cu32), platform::rel(0x80B4_459Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1338usize), local_20);
    write_u32(platform::rel(0x80B7_133Cusize), local_24);
    write_u32(platform::rel(0x80B7_1340usize), local_28);
    write_u32(platform::rel(0x80B7_1344usize), local_14);
    write_u32(platform::rel(0x80B7_1348usize), local_18);
    write_u32(platform::rel(0x80B7_134Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1350usize), local_8);
    write_u32(platform::rel(0x80B7_1354usize), local_c);
    write_u32(platform::rel(0x80B7_1358usize), local_10);
    write_u32(platform::rel(0x80B7_132Cusize), platform::rel(0x80B4_45C4u32));
    write_u32(platform::rel(0x80B7_135Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_132Cu32), platform::rel(0x80A5_0430u32), platform::rel(0x80B7_1320u32), platform::rel(0x80B4_45C4u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A503D0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a503d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A504A0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a50580_80a504a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_0580usize), field_30);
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
/// - Address: `0x80A506F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a506f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50830` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8002be40_80a50830(this: usize) -> u32 {
    call1(0x8002_BE40, this as u32);
    let global = read_f32(platform::rel(0x80B2_CBE4usize));
    let global_2 = read_f32(platform::rel(0x80B2_CBE0usize));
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
    let global_3 = read_f32(platform::rel(0x80B2_CBE8usize));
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
/// - Address: `0x80A508F0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a508f0(this: usize) -> u32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let field_5f4 = read_f32(this + 0x5F4);
    let global = read_f32(platform::rel(0x80B2_CBF0usize));
    let global_2 = read_f32(platform::rel(0x80B2_CBECusize));
    let chosen: u32;
    let chosen_2: f32;
    if fadds(f64::from(global), f64::from(field_5f4)) > fsubs(f64::from(field_6c8), f64::from(global_2)) {
        chosen = 1;
        chosen_2 = fsubs(f64::from(field_6c8), f64::from(global_2));
    } else {
        chosen = 0;
        chosen_2 = fadds(f64::from(global), f64::from(field_5f4));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CBF0usize));
    let global_4 = read_f32(platform::rel(0x80B2_CBF4usize));
    let field_5f8 = read_f32(this + 0x5F8);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x170, global_3);
    write_f32(this + 0x168, fsubs(f64::from(field_5f8), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_ac)));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CBE4usize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CBD8u32), global_3, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2)))) as f32), f64::from(field_ac)), (f64::from(global_4) * f64::from((fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs())) as f32, fsubs(f64::from(field_5f8), f64::from(field_b0)), (fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs(), (fsubs(f64::from(fsubs(f64::from(field_5f4), f64::from(global))), f64::from(chosen_2))).abs(), fsubs(f64::from(field_6c8), f64::from(global_2)));
        return result;
    }
    let chosen_3: f32;
    if fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_ac), f64::from(global_3)))) > fsubs(f64::from(field_6c8), f64::from(global_2)) {
        chosen_3 = fsubs(f64::from(field_6c8), f64::from(global_2));
    } else {
        chosen_3 = fadds(f64::from(global_3), f64::from(fsubs(f64::from(field_ac), f64::from(global_3))));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CBF0usize));
    let global_7 = read_f32(platform::rel(0x80B2_CBF4usize));
    let field_5f8_2 = read_f32(this + 0x5F8);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x628, global_6);
    write_f32(this + 0x61C, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)));
    write_f32(this + 0x624, (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CBD8u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs())) as f32, (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3)))) as f32, global_7, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)), field_5f8_2, (fsubs(f64::from(fsubs(f64::from(fsubs(f64::from(field_ac), f64::from(global_3))), f64::from(global_3))), f64::from(chosen_3))).abs(), fsubs(f64::from(field_6c8), f64::from(global_2)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50A00` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b8700_80a50a00(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CC00usize));
    let global_2 = read_f32(platform::rel(0x80B2_CBF8usize));
    let field_5d0 = read_f32(this + 0x5D0);
    let field_6c8 = read_f32(this + 0x6C8);
    let global_3 = read_f32(platform::rel(0x80B2_CBFCusize));
    let global_4 = read_f32(0x8035_8B78);
    let global_5 = read_f32(0x8035_8B7C);
    let global_6 = read_f32(platform::rel(0x80B2_CBECusize));
    write_u32(stack + 0x1C, 0);
    let global_7 = read_f32(platform::rel(0x80B2_CBF4usize));
    write_u32(stack + 0x20, 0);
    let global_8 = read_f32(platform::rel(0x80B2_CC04usize));
    write_u32(stack + 0x24, 0);
    let global_9 = read_f32(platform::rel(0x80B2_CBE4usize));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CBD8u32), (f64::from(global_7) * f64::from(fadds(f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))), f64::from(fsubs(f64::from(field_6c8), f64::from(global_3)))))) as f32, fsubs(f64::from(field_b0), f64::from(global_8)), global_8, global, (f64::from(global_6) / f64::from(global_5)) as f32, field_b4, ((f64::from(fsubs(f64::from(fsubs(f64::from(field_6c8), f64::from(global_3))), f64::from(fsubs(f64::from(field_5d0), f64::from(global_2))))) / f64::from(global_4)) as f32).abs(), fsubs(f64::from(field_6c8), f64::from(global_3)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A50B60` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a50b60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A50BF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_6b4_80a50bf0(this: usize) {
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
/// - Address: `0x80A50C20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a50c20() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50C30` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80162d00_80a50c30(this: usize) -> u32 {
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
            let global = read_f32(platform::rel(0x80B2_CC08usize));
            let global_2 = read_f32(platform::rel(0x80B2_CC0Cusize));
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

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A50CF0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a50cf0(this: usize) {
    write_u32(this + 0x6A8, 3);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50D00` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c260_80a50d00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x600), 0xFFFF_FFFF);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A50DA0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a50f90_80a50da0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_4950usize));
    let global_2 = read_u32(platform::rel(0x80B4_4954usize));
    let global_3 = read_u32(platform::rel(0x80B4_4958usize));
    let global_4 = read_u32(platform::rel(0x80B4_495Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_4960usize));
    let global_6 = read_u32(platform::rel(0x80B4_4964usize));
    let global_7 = read_u32(platform::rel(0x80B4_4968usize));
    let global_8 = read_u32(platform::rel(0x80B4_496Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_4970usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_0F90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_4968u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_136Cu32), platform::rel(0x80B4_4974u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1378usize), local_20);
    write_u32(platform::rel(0x80B7_137Cusize), local_24);
    write_u32(platform::rel(0x80B7_1380usize), local_28);
    write_u32(platform::rel(0x80B7_1384usize), local_14);
    write_u32(platform::rel(0x80B7_1388usize), local_18);
    write_u32(platform::rel(0x80B7_138Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1390usize), local_8);
    write_u32(platform::rel(0x80B7_1394usize), local_c);
    write_u32(platform::rel(0x80B7_1398usize), local_10);
    write_u32(platform::rel(0x80B7_136Cusize), platform::rel(0x80B4_499Cu32));
    write_u32(platform::rel(0x80B7_139Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_136Cu32), platform::rel(0x80A5_0F30u32), platform::rel(0x80B7_1360u32), platform::rel(0x80B4_499Cu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A50ED0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a50ed0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A50FA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a51080_80a50fa0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_1080usize), field_30);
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
/// - Address: `0x80A511F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a511f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51330` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_8002be40_80a51330(this: usize) -> u32 {
    call1(0x8002_BE40, this as u32);
    let global = read_f32(platform::rel(0x80B2_CC1Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CC18usize));
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global);
    write_u16(this + 0x104, 0xC000);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global_2);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(platform::rel(0x80B2_CC20usize));
    let global_4 = read_f32(0x802E_E514);
    let global_5 = read_f32(platform::rel(0x80B2_CC24usize));
    let global_6 = read_f32(0x802E_E510);
    write_f32(this + 0x620, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(this + 0x61C, fadds(f64::from(global_5), f64::from(global_6)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, global_5, fadds(f64::from(global_3), f64::from(global_4)), global_3);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A513F0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a513f0(this: usize) -> u32 {
    let field_6c8 = read_f32(this + 0x6C8);
    let field_5f4 = read_f32(this + 0x5F4);
    let global = read_f32(platform::rel(0x80B2_CC24usize));
    let global_2 = read_f32(platform::rel(0x80B2_CC28usize));
    let chosen: u32;
    let chosen_2: f32;
    if fsubs(f64::from(field_5f4), f64::from(global)) < fadds(f64::from(global_2), f64::from(field_6c8)) {
        chosen = 1;
        chosen_2 = fadds(f64::from(global_2), f64::from(field_6c8));
    } else {
        chosen = 0;
        chosen_2 = fsubs(f64::from(field_5f4), f64::from(global));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CC24usize));
    let global_4 = read_f32(platform::rel(0x80B2_CC2Cusize));
    let field_5f8 = read_f32(this + 0x5F8);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x170, global_3);
    write_f32(this + 0x168, fsubs(f64::from(field_5f8), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2)))) as f32), f64::from(field_ac)));
    write_f32(this + 0x16C, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CC1Cusize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CC10u32), global_3, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2)))) as f32), f64::from(field_ac)), (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs())) as f32, fsubs(f64::from(field_5f8), f64::from(field_b0)), (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs(), (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f4))), f64::from(chosen_2))).abs(), fadds(f64::from(global_2), f64::from(field_6c8)));
        return result;
    }
    let chosen_3: f32;
    if fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_ac))), f64::from(global_3)) < fadds(f64::from(global_2), f64::from(field_6c8)) {
        chosen_3 = fadds(f64::from(global_2), f64::from(field_6c8));
    } else {
        chosen_3 = fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_ac))), f64::from(global_3));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CC24usize));
    let global_7 = read_f32(platform::rel(0x80B2_CC2Cusize));
    let field_5f8_2 = read_f32(this + 0x5F8);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x628, global_6);
    write_f32(this + 0x61C, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3)))) as f32), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)));
    write_f32(this + 0x624, (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CC10u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs())) as f32, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3)))) as f32, global_7, fsubs(f64::from(field_5f8_2), f64::from(field_b0_2)), field_5f8_2, (fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_ac))))), f64::from(chosen_3))).abs(), fadds(f64::from(global_2), f64::from(field_6c8)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51500` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b8700_80a51500(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CC38usize));
    let global_2 = read_f32(platform::rel(0x80B2_CC30usize));
    let field_5d0 = read_f32(this + 0x5D0);
    let field_6c8 = read_f32(this + 0x6C8);
    let global_3 = read_f32(platform::rel(0x80B2_CC34usize));
    let global_4 = read_f32(0x8035_8B78);
    let global_5 = read_f32(0x8035_8B7C);
    let global_6 = read_f32(platform::rel(0x80B2_CC28usize));
    write_u32(stack + 0x1C, 0);
    let global_7 = read_f32(platform::rel(0x80B2_CC2Cusize));
    write_u32(stack + 0x20, 0);
    let global_8 = read_f32(platform::rel(0x80B2_CC3Cusize));
    write_u32(stack + 0x24, 0);
    let global_9 = read_f32(platform::rel(0x80B2_CC1Cusize));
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
    write_f32(stack + 0xC, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x10, (f64::from(global_6) / f64::from(global_5)) as f32);
    write_f32(stack + 0x14, global);
    write_f32(stack, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_8)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs());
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CC10u32), (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_2), f64::from(field_5d0))), f64::from(fadds(f64::from(global_3), f64::from(field_6c8)))))) as f32, fsubs(f64::from(field_b0), f64::from(global_8)), global_8, global, (f64::from(global_6) / f64::from(global_5)) as f32, field_b4, ((f64::from(fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_6c8))), f64::from(fadds(f64::from(global_2), f64::from(field_5d0))))) / f64::from(global_4)) as f32).abs(), fadds(f64::from(global_3), f64::from(field_6c8)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80152480`.
///
/// # Original (untabled)
/// - Address: `0x80A51660` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_80152480_80a51660(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A516F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_6b4_80a516f0(this: usize) {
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
/// - Address: `0x80A51720` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a51720() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51730` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80162d00_80a51730(this: usize) -> u32 {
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
            call3(0x8015_F4F0, (this + 0x102) as u32, 0x4000, 0x1000);
            call3(0x8015_F4F0, (this + 0x6B4) as u32, 0x1000, 0x200);
            call3(0x8015_F4F0, (this + 0x6BE) as u32, 0x5800, 0xC00);
            let field_dc = read_f32(this + 0xDC);
            let global = read_f32(platform::rel(0x80B2_CC40usize));
            let global_2 = read_f32(platform::rel(0x80B2_CC44usize));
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

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A517F0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a517f0(this: usize) {
    write_u32(this + 0x6A8, 2);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51800` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c260_80a51800(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x600), 0xFFFF_FFFF);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A518A0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a51a90_80a518a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_4D28usize));
    let global_2 = read_u32(platform::rel(0x80B4_4D2Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_4D30usize));
    let global_4 = read_u32(platform::rel(0x80B4_4D34usize));
    let global_5 = read_u32(platform::rel(0x80B4_4D38usize));
    let global_6 = read_u32(platform::rel(0x80B4_4D3Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_4D40usize));
    let global_8 = read_u32(platform::rel(0x80B4_4D44usize));
    let global_9 = read_u32(platform::rel(0x80B4_4D48usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_1A90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_4D40u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_13ACu32), platform::rel(0x80B4_4D4Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_13B8usize), local_20);
    write_u32(platform::rel(0x80B7_13BCusize), local_24);
    write_u32(platform::rel(0x80B7_13C0usize), local_28);
    write_u32(platform::rel(0x80B7_13C4usize), local_14);
    write_u32(platform::rel(0x80B7_13C8usize), local_18);
    write_u32(platform::rel(0x80B7_13CCusize), local_1c);
    write_u32(platform::rel(0x80B7_13D0usize), local_8);
    write_u32(platform::rel(0x80B7_13D4usize), local_c);
    write_u32(platform::rel(0x80B7_13D8usize), local_10);
    write_u32(platform::rel(0x80B7_13ACusize), platform::rel(0x80B4_4D74u32));
    write_u32(platform::rel(0x80B7_13DCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_13ACu32), platform::rel(0x80A5_1A30u32), platform::rel(0x80B7_13A0u32), platform::rel(0x80B4_4D74u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A519D0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a519d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A51AA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a51b80_80a51aa0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_1B80usize), field_30);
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
/// - Address: `0x80A51CF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a51cf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51E30` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_8002be40_80a51e30(this: usize) -> u32 {
    call1(0x8002_BE40, this as u32);
    let global = read_f32(platform::rel(0x80B2_CC50usize));
    let global_2 = read_f32(platform::rel(0x80B2_CC54usize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_u16(this + 0x104, 0);
    write_u16(this + 0x6E0, 0);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, 0x802E_E510, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x600) as u32, this as u32, 0x802E_E510);
    let global_3 = read_f32(0x802E_E510);
    let global_4 = read_f32(0x802E_E514);
    write_f32(this + 0x61C, global_3);
    write_f32(this + 0x620, global_4);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x600) as u32, global_4);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51EE0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_8008c380_80a51ee0(this: usize) -> u32 {
    let field_6cc = read_f32(this + 0x6CC);
    let field_5f8 = read_f32(this + 0x5F8);
    let global = read_f32(platform::rel(0x80B2_CC5Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CC58usize));
    let chosen: u32;
    let chosen_2: f32;
    if fsubs(f64::from(field_5f8), f64::from(global)) < fadds(f64::from(global_2), f64::from(field_6cc)) {
        chosen = 1;
        chosen_2 = fadds(f64::from(global_2), f64::from(field_6cc));
    } else {
        chosen = 0;
        chosen_2 = fsubs(f64::from(field_5f8), f64::from(global));
    }
    let global_3 = read_f32(platform::rel(0x80B2_CC5Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_CC60usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_5f4 = read_f32(this + 0x5F4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x164, fsubs(f64::from(field_5f4), f64::from(field_ac)));
    write_f32(this + 0x168, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2)))) as f32), f64::from(field_b0)));
    write_f32(this + 0x170, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs())) as f32);
    if chosen != 0 {
        let global_5 = read_f32(platform::rel(0x80B2_CC50usize));
        write_f32(this + 0x61C, global_5);
        write_f32(this + 0x620, global_5);
        write_f32(this + 0x624, global_5);
        write_f32(this + 0x628, global_5);
        let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x600) as u32, platform::rel(0x80B2_CC48u32), global_3, (f64::from(global_4) * f64::from((fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs())) as f32, field_b0, fsubs(f64::from((f64::from(global_4) * f64::from(fadds(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2)))) as f32), f64::from(field_b0)), global_4, (fsubs(f64::from(fadds(f64::from(global), f64::from(field_5f8))), f64::from(chosen_2))).abs(), fadds(f64::from(global_2), f64::from(field_6cc)));
        return result;
    }
    let chosen_3: f32;
    if fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_b0))), f64::from(global_3)) < fadds(f64::from(global_2), f64::from(field_6cc)) {
        chosen_3 = fadds(f64::from(global_2), f64::from(field_6cc));
    } else {
        chosen_3 = fsubs(f64::from(fadds(f64::from(global_3), f64::from(field_b0))), f64::from(global_3));
    }
    let global_6 = read_f32(platform::rel(0x80B2_CC5Cusize));
    let global_7 = read_f32(platform::rel(0x80B2_CC60usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5f4_2 = read_f32(this + 0x5F4);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x624, global_6);
    write_f32(this + 0x61C, fsubs(f64::from(field_5f4_2), f64::from(field_ac_2)));
    write_f32(this + 0x620, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)));
    write_f32(this + 0x628, (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs())) as f32);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x600) as u32, platform::rel(0x80B2_CC48u32), (f64::from(global_7) * f64::from((fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs())) as f32, field_5f4_2, fsubs(f64::from((f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32), f64::from(field_b0_2)), (f64::from(global_7) * f64::from(fadds(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3)))) as f32, global_7, (fsubs(f64::from(fadds(f64::from(global_3), f64::from(fadds(f64::from(global_3), f64::from(field_b0))))), f64::from(chosen_3))).abs(), fadds(f64::from(global_2), f64::from(field_6cc)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A51FF0` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_800b8700_80a51ff0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_CC58usize));
    let global_2 = read_f32(platform::rel(0x80B2_CC64usize));
    let field_6cc = read_f32(this + 0x6CC);
    let field_5d4 = read_f32(this + 0x5D4);
    let global_3 = read_f32(0x8035_8B6C);
    let global_4 = read_f32(0x8035_8B70);
    let global_5 = read_f32(platform::rel(0x80B2_CC68usize));
    write_u32(stack + 0x1C, 0);
    let global_6 = read_f32(platform::rel(0x80B2_CC50usize));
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
    write_f32(stack + 0xC, (f64::from(global) / f64::from(global_3)) as f32);
    write_f32(stack + 0x10, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs());
    write_f32(stack + 0x14, global_5);
    write_f32(stack, field_ac);
    write_f32(stack + 4, fadds(f64::from(global), f64::from(field_6cc)));
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fadds(f64::from(global), f64::from(field_6cc)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, (f64::from(global) / f64::from(global_3)) as f32);
    write_f32(stack + 0x2C, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs());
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_CC48u32), global_5, field_ac, field_b4, (f64::from(global) / f64::from(global_3)) as f32, ((f64::from(fsubs(f64::from(fadds(f64::from(global_2), f64::from(field_5d4))), f64::from(fadds(f64::from(global), f64::from(field_6cc))))) / f64::from(global_4)) as f32).abs(), fadds(f64::from(global), f64::from(field_6cc)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Writes fixed values, starting at `+0x6B4`.
///
/// # Original (untabled)
/// - Address: `0x80A52280` (`d_enemiesNP`), 44 bytes.
pub unsafe fn reset_6b4_80a52280(this: usize) {
    write_u16(this + 0x6B4, 0);
    write_u16(this + 0x6B6, 0);
    write_u16(this + 0x6B8, 0);
    write_u16(this + 0x6BA, 0);
    write_u16(this + 0x6BC, 0);
    write_u16(this + 0x6BE, 0);
    write_u16(this + 0x6C0, 0);
    write_u16(this + 0x6C2, 0);
    write_u16(this + 0x6C4, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A522B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a522b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A522C0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80162d00_80a522c0(this: usize) -> u32 {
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
            let field_7f4d3390 = read_u16((((((u32::from(field_ac >= field_ac_2)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_add(platform::rel(0x80B2_CC70u32))) as usize) as i16 as u32;
            let method_call = platform::guest_fn!(0x8015_F4F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x102) as u32, field_7f4d3390, 0x2000, field_ac);
            let field_7f4d338c = read_u16((((((u32::from(field_ac >= field_ac_2)).leading_zeros()).rotate_left(28)) & 0x1FE).wrapping_add(platform::rel(0x80B2_CC74u32))) as usize) as i16 as u32;
            call5(0x8015_F200, (this + 0x6E0) as u32, field_7f4d338c, 2, 0x1000, 0x100);
            let field_dc = read_f32(this + 0xDC);
            let field_6e0 = read_u16(this + 0x6E0) as i16 as u32;
            let global = read_f32(platform::rel(0x80B2_CC78usize));
            let global_2 = read_f32(platform::rel(0x80B2_CC7Cusize));
            write_u16(this + 0x6B4, field_6e0 as u16);
            write_u16(this + 0x6BA, (0u32.wrapping_sub((field_6e0 as i32 >> 1) as u32)) as u16);
            write_u16(this + 0x6BC, (0u32.wrapping_sub((field_6e0 as i32 >> 2) as u32)) as u16);
            write_u16(this + 0x6BE, 0u32.wrapping_sub(field_6e0) as u16);
            write_u16(this + 0x6C0, (0u32.wrapping_sub((field_6e0 as i32 >> 1) as u32)) as u16);
            let chosen_3: f32;
            if fsubs(f64::from(field_dc), f64::from(global)) < global_2 {
                chosen_3 = global_2;
            } else {
                chosen_3 = fsubs(f64::from(field_dc), f64::from(global));
            }
            write_f32(this + 0xDC, chosen_3);
            write_f32(this + 0xE0, chosen_3);
            write_f32(this + 0xE4, chosen_3);
            chosen_2 = 0u32.wrapping_sub(field_6e0);
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80A523F0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6a8_80a523f0(this: usize) {
    write_u32(this + 0x6A8, 0);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A52400` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c260_80a52400(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x600), 0xFFFF_FFFF);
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A524A0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a52690_80a524a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_5100usize));
    let global_2 = read_u32(platform::rel(0x80B4_5104usize));
    let global_3 = read_u32(platform::rel(0x80B4_5108usize));
    let global_4 = read_u32(platform::rel(0x80B4_510Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_5110usize));
    let global_6 = read_u32(platform::rel(0x80B4_5114usize));
    let global_7 = read_u32(platform::rel(0x80B4_5118usize));
    let global_8 = read_u32(platform::rel(0x80B4_511Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_5120usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_2690usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_5118u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_13ECu32), platform::rel(0x80B4_5124u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_13F8usize), local_20);
    write_u32(platform::rel(0x80B7_13FCusize), local_24);
    write_u32(platform::rel(0x80B7_1400usize), local_28);
    write_u32(platform::rel(0x80B7_1404usize), local_14);
    write_u32(platform::rel(0x80B7_1408usize), local_18);
    write_u32(platform::rel(0x80B7_140Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1410usize), local_8);
    write_u32(platform::rel(0x80B7_1414usize), local_c);
    write_u32(platform::rel(0x80B7_1418usize), local_10);
    write_u32(platform::rel(0x80B7_13ECusize), platform::rel(0x80B4_5148u32));
    write_u32(platform::rel(0x80B7_141Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_13ECu32), platform::rel(0x80A5_2630u32), platform::rel(0x80B7_13E0u32), platform::rel(0x80B4_5148u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A525D0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a525d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A526A0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a52780_80a526a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_2780usize), field_30);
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
/// - Address: `0x80A528F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a528f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A52A20` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80a52a20(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B4_51D0u32), platform::rel(0x80B4_51BCu32), global);
    write_u32(this + 0x540, result);
    let result_2 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B4_51DCu32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B4_51DCu32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_6
}

/// Calls `0x8008C3E0`.
///
/// # Original (untabled)
/// - Address: `0x80A52B60` (`d_enemiesNP`), 20 bytes.
pub unsafe fn forward_to_8008c3e0_80a52b60(arg3: u32) -> u32 {
    let result = call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x80B2_CC80u32));
    result
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80A52B80` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_801680e0_80a52b80(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_CCA8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    write_u8(this + 0x5B8, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A52C50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a52c50() {
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80A52C60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_80a52c60(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A52C70` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a52c70(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x28E, stack as u32, 0);
    result_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A52DF0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn create_80a52df0() -> u32 {
    let result = call1(0x8016_28C0, 0x5F0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_5588u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_5588u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_54B8u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A52E80` (`d_enemiesNP`), 132 bytes.
pub unsafe fn create_80a52e80() -> u32 {
    let result = call1(0x8016_28C0, 0x5F0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_5588u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_5588u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_54B8u32));
    }
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A52F10` (`d_enemiesNP`), 596 bytes.
pub unsafe fn step_through_80a53710_80a52f10(this: usize) -> u32 {
    let field_8 = u32::from(read_u16(this + 8));
    if field_8 == 0x51 {
        write_u32(this + 0x5D0, 0);
    } else {
        write_u32(this + 0x5D0, 1);
    }
    call1(platform::rel(0x80A5_3710usize), this as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x36D, 0);
    write_u32(this + 0x5D4, field_4 & 0xF);
    call4(0x800B_86F0, (this + 0x484) as u32, 1, 1, 1);
    let field_5d0 = read_u32(this + 0x5D0);
    let chosen: f32;
    let chosen_2: f32;
    if field_5d0 == 0 {
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_CD64usize));
        let global_2 = read_f32(platform::rel(0x80B2_CD60usize));
        write_f32(this + 0xB4, global_2);
        write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global)));
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_CD18u32), field_b0, global_2);
        let field_5d4 = read_u32(this + 0x5D4);
        if field_5d4 == 2 {
            call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_CCE8u32), platform::rel(0x80B2_CCF8u32), 0);
        } else {
            call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_CCD8u32), platform::rel(0x80B2_CCF8u32), 0);
        }
        let global_3 = read_f32(platform::rel(0x80B2_CD68usize));
        let global_4 = read_f32(platform::rel(0x80B2_CD6Cusize));
        let global_5 = read_f32(platform::rel(0x80B2_CCCCusize));
        let global_6 = read_f32(platform::rel(0x80B2_CCC8usize));
        let global_7 = read_f32(platform::rel(0x80B2_CCD4usize));
        let global_8 = read_f32(platform::rel(0x80B2_CCD0usize));
        write_f32(this + 0xD0, global_3);
        write_f32(this + 0xD4, global_4);
        write_f32(this + 0xD8, global_3);
        write_f32(this + 0x320, global_6);
        write_f32(this + 0x324, global_5);
        write_f32(this + 0x318, global_8);
        write_f32(this + 0x31C, global_7);
        chosen = global_3;
        chosen_2 = global_7;
    } else {
        let field_b0_2 = read_f32(this + 0xB0);
        let global_9 = read_f32(platform::rel(0x80B2_CD70usize));
        let global_10 = read_f32(platform::rel(0x80B2_CD74usize));
        write_f32(this + 0xB0, fsubs(f64::from(field_b0_2), f64::from(global_9)));
        write_f32(this + 0xB4, global_10);
        write_u32(this + 0x5BC, 0x1180_4101);
        write_u32(this + 0x5C0, 0xFFFE_1000);
        write_u32(this + 0x5C4, 0x0001_F000);
        write_u32(this + 0x5C8, 0x5000);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_CD3Cu32), 0x0001_F000, 0xFFFE_1000, 0x1180_4101, fsubs(f64::from(field_b0_2), f64::from(global_9)), field_b0_2);
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0x5BC) as u32, platform::rel(0x80B2_CD08u32), 0);
        let global_11 = read_f32(platform::rel(0x80B2_CD68usize));
        let global_12 = read_f32(platform::rel(0x80B2_CD78usize));
        let global_13 = read_f32(platform::rel(0x80B2_CD7Cusize));
        write_f32(this + 0xD0, global_11);
        write_f32(this + 0xD4, global_12);
        write_f32(this + 0xD8, global_11);
        write_f32(this + 0x320, global_11);
        write_f32(this + 0x324, global_13);
        chosen = global_12;
        chosen_2 = global_11;
    }
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, chosen, chosen_2);
    let field_5d4_2 = read_u32(this + 0x5D4);
    let global_14 = read_f32(platform::rel(0x80B2_CD80usize));
    let global_15 = read_f32(platform::rel(0x80B2_CD68usize));
    let global_16 = read_f32(platform::rel(0x80B2_CD84usize));
    let global_17 = read_f32(platform::rel(0x80B2_CD88usize));
    write_f32(this + 0xDC, global_14);
    write_f32(this + 0xE0, global_14);
    write_f32(this + 0xE4, global_14);
    write_f32(this + 0xF4, global_15);
    write_f32(this + 0xF8, global_16);
    write_f32(this + 0xFC, global_15);
    write_f32(this + 0x114, global_17);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    if field_5d4_2 == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_14F0u32), global_16, global_15, global_14);
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_1430u32), global_16, global_15, global_14);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A53170` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a53170(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A531C0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_801c0bd0_80a531c0(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_5cc = read_f32(this + 0x5CC);
    let field_b0 = read_f32(this + 0xB0);
    let field_5e4 = read_f32(this + 0x5E4);
    let field_5e8 = read_f32(this + 0x5E8);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, fadds(f64::from(field_5e4), f64::from(fadds(f64::from(field_ac), f64::from(field_5cc)))), fadds(f64::from(field_b0), f64::from(field_5e8)), field_b4, field_b0);
    let field_d4 = read_f32(this + 0xD4);
    let global = read_f32(platform::rel(0x80B2_CD68usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x40) as u32, global, field_d4, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x40) as u32, (this + 0x7C) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 8, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 8) as u32);
    let field_d4_2 = read_f32(this + 0xD4);
    let global_2 = read_f32(platform::rel(0x80B2_CD68usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, global_2, -field_d4_2, global_2);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x10) as u32, (this + 0x7C) as u32);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack + 4, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 4) as u32);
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

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A532F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a532f0() -> u32 {
    1
}

/// Calls `0x8009FE40`.
///
/// # Original (untabled)
/// - Address: `0x80A53300` (`d_enemiesNP`), 100 bytes.
pub unsafe fn call_8009fe40_80a53300(this: usize) -> u32 {
    let result = call1(0x8009_FE40, this as u32);
    let field_414 = read_f32(this + 0x414);
    let global = read_f32(platform::rel(0x80B2_CD8Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_CD90usize));
    let global_3 = read_f32(platform::rel(0x80B2_CD84usize));
    let global_4 = read_f32(platform::rel(0x80B2_CD94usize));
    write_f32(this + 0x414, (f64::from(global) * f64::from(field_414)) as f32);
    write_f32(this + 0x418, global_2);
    write_f32(this + 0x41C, global_3);
    write_f32(this + 0x420, global_4);
    result
}

/// Calls `0x8009F840`.
///
/// # Original (untabled)
/// - Address: `0x80A53370` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_8009f840_80a53370(this: usize) -> u32 {
    let result = call1(0x8009_F840, this as u32);
    write_u16(this + 0x102, 0);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A533B0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8009ffc0_80a533b0(arg3: u32, arg4: usize, arg5: usize, arg6: u32) -> u32 {
    let field_54 = read_f32(arg4 + 0x54);
    let field_74 = read_f32(arg4 + 0x74);
    let object_4 = read_u32(arg5 + 4) as usize;
    if field_54.abs() > field_74.abs() {
        let global = read_f32(platform::rel(0x80B2_CD68usize));
        if !(field_74 < global) {
            let method_call = platform::guest_fn!(0x8009_FFC0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call(arg3, arg4 as u32, arg5 as u32, platform::rel(0x80B3_0000u32), arg3, field_74, field_54.abs());
            return 1;
        }
        let field_10d4 = read_u32(object_4 + 0x10D4);
        if field_10d4 & 2 == 0 {
            let method_call = platform::guest_fn!(0x8009_FFC0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call(arg3, arg4 as u32, arg5 as u32, platform::rel(0x80B3_0000u32), arg3, field_74, field_54.abs());
            return 1;
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call(object_4 as u32, arg3, 0, platform::rel(0x80B3_0000u32), arg3, field_74, field_54.abs());
    } else {
        let method_call = platform::guest_fn!(0x8009_FFC0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call(arg3, arg4 as u32, arg5 as u32, arg6, arg3, field_74, field_54.abs());
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A53440` (`d_enemiesNP`), 316 bytes.
pub unsafe fn step_through_800943d0_80a53440(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_d4 = read_f32(this + 0xD4);
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let global = read_f32(platform::rel(0x80B2_CDB8usize));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_d4)));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(field_d0)));
    write_f32(stack + 8, global);
    if arg4 == 0 {
        let method_call = platform::guest_fn!(0x8009_43D0, fn(u32, f32, f32, f32) -> u32);
        method_call(stack as u32, fadds(f64::from(field_ac), f64::from(field_d0)), field_ac, fadds(f64::from(field_b0), f64::from(field_d4)));
    }
    let pointer = read_u32(0x8042_9F10) as usize;
    let field_154 = read_u32(pointer + 0x154);
    call3(0x800A_7C60, pointer as u32, field_154, (this + 0xAC) as u32);
    let global_2 = read_u32(0x8042_9F10);
    call2(0x800A_7C00, global_2, 0);
    let pointer_2 = read_u32(0x8042_9F10) as usize;
    let field_154_2 = read_u32(pointer_2 + 0x154);
    let result_4 = call2(0x8009_F6F0, (this + 0x510) as u32, field_154_2);
    let global_3 = read_u32(platform::rel(0x80B2_CD98usize));
    write_u32(stack + 0x10, global_3);
    let global_4 = read_u32(platform::rel(0x80B2_CDB4usize));
    write_u32(stack + 0x2C, global_4);
    let global_5 = read_u32(platform::rel(0x80B2_CDA4usize));
    let global_6 = read_u32(platform::rel(0x80B2_CDA8usize));
    let global_7 = read_u32(platform::rel(0x80B2_CDB0usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_8 = read_f32(0x8042_C2D4);
    let global_9 = read_f32(0x8042_C2D8);
    let global_10 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x1C, global_5);
    let local_18 = read_f32(stack + 0x10);
    let local_35 = u32::from(read_u8(stack + 0x2D));
    let global_11 = read_u32(platform::rel(0x80B2_CD9Cusize));
    let global_12 = read_u32(platform::rel(0x80B2_CDA0usize));
    write_u32(stack + 0x14, global_11);
    write_u32(stack + 0x18, global_12);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_18);
    write_f32(this + 0x418, global_8);
    write_f32(this + 0x41C, global_9);
    write_f32(this + 0x420, global_10);
    write_u32(this + 0x424, global_6);
    write_u32(this + 0x428, result_4);
    write_u32(this + 0x42C, global_7);
    write_u8(this + 0x430, field_348 as u8);
    write_u8(this + 0x431, local_35 as u8);
    write_u32(stack + 0x20, global_6);
    write_u32(stack + 0x28, global_7);
    write_f32(stack + 0x14, global_8);
    write_f32(stack + 0x18, global_9);
    write_f32(stack + 0x1C, global_10);
    write_u32(stack + 0x24, result_4);
    write_u8(stack + 0x2C, field_348 as u8);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A53580` (`d_enemiesNP`), 396 bytes.
pub unsafe fn step_through_800b8700_80a53580(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let field_5d0 = read_u32(this + 0x5D0);
    let chosen: u32;
    if field_5d0 == 0 {
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_CDBCusize));
        let field_b4 = read_f32(this + 0xB4);
        let field_ac = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x80B2_CDC0usize));
        let global_3 = read_f32(platform::rel(0x80B2_CDC4usize));
        let global_4 = read_f32(platform::rel(0x80B2_CDC8usize));
        write_f32(stack + 0x18, field_ac);
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global)));
        write_f32(stack + 0x20, field_b4);
        write_f32(stack + 0xC, global_2);
        write_f32(stack + 0x10, global_3);
        write_f32(stack + 0x14, global_4);
        chosen = 0;
    } else {
        let field_b0_2 = read_f32(this + 0xB0);
        let global_5 = read_f32(platform::rel(0x80B2_CDCCusize));
        let field_b4_2 = read_f32(this + 0xB4);
        let field_ac_2 = read_f32(this + 0xAC);
        let global_6 = read_f32(platform::rel(0x80B2_CDD0usize));
        let global_7 = read_f32(platform::rel(0x80B2_CDD4usize));
        let global_8 = read_f32(platform::rel(0x80B2_CD80usize));
        write_f32(stack + 0x18, field_ac_2);
        write_f32(stack + 0x1C, fsubs(f64::from(field_b0_2), f64::from(global_5)));
        write_f32(stack + 0x20, field_b4_2);
        write_f32(stack + 0xC, global_6);
        write_f32(stack + 0x10, global_7);
        write_f32(stack + 0x14, global_8);
        chosen = 1;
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
    let global_9 = read_f32(platform::rel(0x80B2_CD68usize));
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_u32(stack + 0x24, (chosen << 4) | 0x104);
    write_f32(stack + 0x28, local_20);
    write_f32(stack + 0x2C, local_24);
    write_f32(stack + 0x30, local_28);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, local_1c);
    write_f32(stack + 0x34, local_14);
    write_f32(stack + 0x38, local_18);
    write_f32(stack + 0x3C, local_1c);
    write_f32(stack + 0x40, global_9);
    write_f32(stack + 0x44, global_9);
    write_f32(stack + 0x48, global_9);
    write_f32(stack + 0x4C, global_9);
    write_f32(stack + 0x50, global_9);
    write_f32(stack + 0x54, global_9);
    write_f32(stack + 0x58, global_9);
    write_f32(stack + 0x5C, global_9);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, 0, platform::rel(0x80B2_CCB0u32), local_28, local_24, local_20, local_14, local_18, local_1c);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A53B30` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_8006ced0_80a53b30(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_CED0, stack as u32, this as u32);
    let field_5d0 = read_u32(this + 0x5D0);
    let chosen: u32;
    if field_5d0 == 0 {
        let result_2 = call5(0x8016_C890, platform::rel(0x80B4_5578u32), 0, stack as u32, 0, 0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Writes fixed values, starting at `+0x5DC`.
///
/// # Original (untabled)
/// - Address: `0x80A53B90` (`d_enemiesNP`), 36 bytes.
pub unsafe fn reset_5dc_80a53b90(this: usize) {
    let field_5d0 = read_u32(this + 0x5D0);
    write_u8(this + 0x5DC, 0);
    if field_5d0 != 1 {
        return;
    }
    write_u32(this + 0x5BC, 0x1180_4101);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53BC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53bc0() {
}

/// Calls `0x80169F80`.
///
/// # Original (untabled)
/// - Address: `0x80A53C70` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80169f80_80a53c70(this: usize) -> u32 {
    write_u8(this + 0x5B8, 1);
    let global = read_f32(platform::rel(0x80B2_CDFCusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53c90() {
}

/// Writes fixed values, starting at `+0x5D8`.
///
/// # Original (untabled)
/// - Address: `0x80A53D10` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_5d8_80a53d10(this: usize) {
    write_u16(this + 0x5D8, 8);
    write_u16(this + 0x5DA, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53D30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53d30() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A53D40` (`d_enemiesNP`), 104 bytes.
pub unsafe fn call_slot_d4_80a53d40(this: usize) -> u32 {
    let field_5d8 = u32::from(read_u16(this + 0x5D8));
    if field_5d8 != 0 {
        write_u16(this + 0x5D8, field_5d8.wrapping_sub(1) as u16);
        if field_5d8.wrapping_sub(1) & 2 == 0 {
            return this as u32;
        }
        let field_5da = u32::from(read_u16(this + 0x5DA));
        write_u16(this + 0x5DA, (field_5da ^ 1) as u16);
        let field_7f4d3200 = read_f32((((field_5da ^ 1) << 2).wrapping_add(platform::rel(0x80B2_CE00u32))) as usize);
        write_f32(this + 0x5CC, field_7f4d3200);
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80B2_CD68usize));
    write_f32(this + 0x5CC, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_1530u32));
    result
}

/// Calls `0x80169F80`.
///
/// # Original (untabled)
/// - Address: `0x80A53DB0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80169f80_80a53db0(this: usize) -> u32 {
    write_u8(this + 0x5B8, 1);
    let global = read_f32(platform::rel(0x80B2_CDFCusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53DD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53dd0() {
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A53E50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a53e50(this: usize) {
    let global = read_f32(platform::rel(0x80B2_CD68usize));
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53E60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53e60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A53FF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a53ff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A54000` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a54000() {
}

/// Calls `0x8006D000`.
///
/// # Original (untabled)
/// - Address: `0x80A54090` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8006d000_80a54090(arg3: u32) -> u32 {
    let result = call1(0x8006_D000, arg3.wrapping_add(0x1EC));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A540A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a540a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A54220` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a54220() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A54230` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8006cde0_80a54230(this: usize) -> u32 {
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: u32;
    if field_459 != 0 {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_7f4d31e8 = read_u16(((field_459 << 1).wrapping_add(platform::rel(0x80B2_CE18u32))) as usize) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_add(0x80) as u16);
        write_u16(this + 0x102, field_102.wrapping_sub(field_7f4d31e8) as u16);
        chosen = field_7f4d31e8;
        chosen_2 = field_459 << 1;
        chosen_3 = field_104.wrapping_add(0x80);
    } else {
        let field_104_2 = read_u16(this + 0x104) as i16 as u32;
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let field_7f4d31e8_2 = read_u16(((field_459 << 1).wrapping_add(platform::rel(0x80B2_CE18u32))) as usize) as i16 as u32;
        write_u16(this + 0x104, field_104_2.wrapping_sub(0x80) as u16);
        write_u16(this + 0x102, field_102_2.wrapping_add(field_7f4d31e8_2) as u16);
        chosen = platform::rel(0x80B2_CE18u32);
        chosen_2 = field_102_2;
        chosen_3 = field_104_2.wrapping_sub(0x80);
    }
    call4(0x8006_CDE0, this as u32, chosen, chosen_2, chosen_3);
    call1(0x8006_CD40, this as u32);
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        let field_459_2 = u32::from(read_u8(this + 0x459));
        if field_459_2 != 0 {
            let field_5e0 = read_u32(this + 0x5E0);
            let field_7f4d31e0 = read_f32(((field_5e0 << 2).wrapping_add(platform::rel(0x80B2_CE20u32))) as usize);
            write_f32(this + 0x5E4, field_7f4d31e0);
        } else {
            let field_5e0_2 = read_u32(this + 0x5E0);
            let field_7f4d31e0_2 = read_f32(((field_5e0_2 << 2).wrapping_add(platform::rel(0x80B2_CE20u32))) as usize);
            write_f32(this + 0x5E4, -field_7f4d31e0_2);
        }
        let field_5e0_3 = read_u32(this + 0x5E0);
        write_u32(this + 0x5E0, field_5e0_3.wrapping_add(1));
        if (field_5e0_3.wrapping_add(1) as i32) >= (0xCu32 as i32) {
            write_u32(this + 0x5E0, 0);
        }
    }
    let result_3 = call1(platform::rel(0x80A5_3850usize), this as u32);
    result_3
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80A54340` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_800a7e90_80a54340(this: usize) -> u32 {
    let result = call1(0x800A_7E90, this as u32);
    let field_5d0 = read_u32(this + 0x5D0);
    if field_5d0 == 1 {
        write_u32(this + 0x488, 0x3C);
        write_u32(this + 0x48C, 0x3C);
    } else {
        write_u32(this + 0x488, 0x96);
        write_u32(this + 0x48C, 0x96);
    }
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80A543A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80a543a0(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Calls `0x800A7F40`.
///
/// # Original (untabled)
/// - Address: `0x80A543B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f40_80a543b0(arg3: u32) -> u32 {
    let result = call1(0x800A_7F40, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A543C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a543c0() -> u32 {
    0
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A543D0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a543d0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A54400` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a54400(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A54430` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a54430() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A54440` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a54440() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A54450` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a54450() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A54460` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80a54460(arg3: u32, arg4: u32) {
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

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A544F0` (`d_enemiesNP`), 1808 bytes.
pub unsafe fn step_through_8015f7c0_80a544f0() -> u32 {
    // The original's frame of 0x170 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 90]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_5820usize));
    let global_2 = read_u32(platform::rel(0x80B4_5824usize));
    let global_3 = read_u32(platform::rel(0x80B4_5828usize));
    let global_4 = read_u32(platform::rel(0x80B4_582Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_5830usize));
    let global_6 = read_u32(platform::rel(0x80B4_5834usize));
    let global_7 = read_u32(platform::rel(0x80B4_5838usize));
    let global_8 = read_u32(platform::rel(0x80B4_583Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_5840usize));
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
    method_call(platform::rel(0x80B7_1430u32), platform::rel(0x80B4_5964u32), platform::rel(0x80B4_5838u32), global_8, global_7, global_6, global_5, global_4);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B7_1430usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_143Cusize), local_140);
    write_u32(platform::rel(0x80B7_1440usize), local_144);
    write_u32(platform::rel(0x80B7_1444usize), local_148);
    write_u32(platform::rel(0x80B7_1448usize), local_134);
    write_u32(platform::rel(0x80B7_144Cusize), local_138);
    write_u32(platform::rel(0x80B7_1450usize), local_13c);
    write_u32(platform::rel(0x80B7_1454usize), local_128);
    write_u32(platform::rel(0x80B7_1458usize), local_12c);
    write_u32(platform::rel(0x80B7_145Cusize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1430u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_1420u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_10 = read_u32(platform::rel(0x80B4_5844usize));
    let global_11 = read_u32(platform::rel(0x80B4_5848usize));
    let global_12 = read_u32(platform::rel(0x80B4_584Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_5850usize));
    let global_14 = read_u32(platform::rel(0x80B4_5854usize));
    let global_15 = read_u32(platform::rel(0x80B4_5858usize));
    let global_16 = read_u32(platform::rel(0x80B4_585Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_5860usize));
    let global_18 = read_u32(platform::rel(0x80B4_5864usize));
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
    method_call(platform::rel(0x80B7_1470u32), platform::rel(0x80B4_5980u32), platform::rel(0x80B4_585Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_1470usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_147Cusize), local_11c);
    write_u32(platform::rel(0x80B7_1480usize), local_120);
    write_u32(platform::rel(0x80B7_1484usize), local_124);
    write_u32(platform::rel(0x80B7_1488usize), local_110);
    write_u32(platform::rel(0x80B7_148Cusize), local_114);
    write_u32(platform::rel(0x80B7_1490usize), local_118);
    write_u32(platform::rel(0x80B7_1494usize), local_104);
    write_u32(platform::rel(0x80B7_1498usize), local_108);
    write_u32(platform::rel(0x80B7_149Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1470u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_1460u32), local_108, local_104, local_118, local_114, local_110);
    let global_19 = read_u32(platform::rel(0x80B4_5868usize));
    let global_20 = read_u32(platform::rel(0x80B4_586Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_5870usize));
    let global_22 = read_u32(platform::rel(0x80B4_5874usize));
    let global_23 = read_u32(platform::rel(0x80B4_5878usize));
    let global_24 = read_u32(platform::rel(0x80B4_587Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_5880usize));
    let global_26 = read_u32(platform::rel(0x80B4_5884usize));
    let global_27 = read_u32(platform::rel(0x80B4_5888usize));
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
    method_call(platform::rel(0x80B7_14B0u32), platform::rel(0x80B4_59A4u32), platform::rel(0x80B4_5880u32), global_26, global_25, global_24, global_23, global_22);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_14B0usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_14BCusize), local_f8);
    write_u32(platform::rel(0x80B7_14C0usize), local_fc);
    write_u32(platform::rel(0x80B7_14C4usize), local_100);
    write_u32(platform::rel(0x80B7_14C8usize), local_ec);
    write_u32(platform::rel(0x80B7_14CCusize), local_f0);
    write_u32(platform::rel(0x80B7_14D0usize), local_f4);
    write_u32(platform::rel(0x80B7_14D4usize), local_e0);
    write_u32(platform::rel(0x80B7_14D8usize), local_e4);
    write_u32(platform::rel(0x80B7_14DCusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_14B0u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_14A0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_28 = read_u32(platform::rel(0x80B4_588Cusize));
    let global_29 = read_u32(platform::rel(0x80B4_5890usize));
    let global_30 = read_u32(platform::rel(0x80B4_5894usize));
    let global_31 = read_u32(platform::rel(0x80B4_5898usize));
    let global_32 = read_u32(platform::rel(0x80B4_589Cusize));
    let global_33 = read_u32(platform::rel(0x80B4_58A0usize));
    let global_34 = read_u32(platform::rel(0x80B4_58A4usize));
    let global_35 = read_u32(platform::rel(0x80B4_58A8usize));
    let global_36 = read_u32(platform::rel(0x80B4_58ACusize));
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
    method_call(platform::rel(0x80B7_14F0u32), platform::rel(0x80B4_59C4u32), platform::rel(0x80B4_58A4u32), global_35, global_34, global_33, global_32, global_31);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_14F0usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_14FCusize), local_d4);
    write_u32(platform::rel(0x80B7_1500usize), local_d8);
    write_u32(platform::rel(0x80B7_1504usize), local_dc);
    write_u32(platform::rel(0x80B7_1508usize), local_c8);
    write_u32(platform::rel(0x80B7_150Cusize), local_cc);
    write_u32(platform::rel(0x80B7_1510usize), local_d0);
    write_u32(platform::rel(0x80B7_1514usize), local_bc);
    write_u32(platform::rel(0x80B7_1518usize), local_c0);
    write_u32(platform::rel(0x80B7_151Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_14F0u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_14E0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_37 = read_u32(platform::rel(0x80B4_58B0usize));
    let global_38 = read_u32(platform::rel(0x80B4_58B4usize));
    let global_39 = read_u32(platform::rel(0x80B4_58B8usize));
    let global_40 = read_u32(platform::rel(0x80B4_58BCusize));
    let global_41 = read_u32(platform::rel(0x80B4_58C0usize));
    let global_42 = read_u32(platform::rel(0x80B4_58C4usize));
    let global_43 = read_u32(platform::rel(0x80B4_58C8usize));
    let global_44 = read_u32(platform::rel(0x80B4_58CCusize));
    let global_45 = read_u32(platform::rel(0x80B4_58D0usize));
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
    method_call(platform::rel(0x80B7_1530u32), platform::rel(0x80B4_59ECu32), platform::rel(0x80B4_58C8u32), global_44, global_43, global_42, global_41, global_40);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_1530usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_153Cusize), local_b0);
    write_u32(platform::rel(0x80B7_1540usize), local_b4);
    write_u32(platform::rel(0x80B7_1544usize), local_b8);
    write_u32(platform::rel(0x80B7_1548usize), local_a4);
    write_u32(platform::rel(0x80B7_154Cusize), local_a8);
    write_u32(platform::rel(0x80B7_1550usize), local_ac);
    write_u32(platform::rel(0x80B7_1554usize), local_98);
    write_u32(platform::rel(0x80B7_1558usize), local_9c);
    write_u32(platform::rel(0x80B7_155Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1530u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_1520u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_46 = read_u32(platform::rel(0x80B4_58D4usize));
    let global_47 = read_u32(platform::rel(0x80B4_58D8usize));
    let global_48 = read_u32(platform::rel(0x80B4_58DCusize));
    let global_49 = read_u32(platform::rel(0x80B4_58E0usize));
    let global_50 = read_u32(platform::rel(0x80B4_58E4usize));
    let global_51 = read_u32(platform::rel(0x80B4_58E8usize));
    let global_52 = read_u32(platform::rel(0x80B4_58ECusize));
    let global_53 = read_u32(platform::rel(0x80B4_58F0usize));
    let global_54 = read_u32(platform::rel(0x80B4_58F4usize));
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
    method_call(platform::rel(0x80B7_1570u32), platform::rel(0x80B4_5A0Cu32), platform::rel(0x80B4_58ECu32), global_53, global_52, global_51, global_50, global_49);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_1570usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_157Cusize), local_8c);
    write_u32(platform::rel(0x80B7_1580usize), local_90);
    write_u32(platform::rel(0x80B7_1584usize), local_94);
    write_u32(platform::rel(0x80B7_1588usize), local_80);
    write_u32(platform::rel(0x80B7_158Cusize), local_84);
    write_u32(platform::rel(0x80B7_1590usize), local_88);
    write_u32(platform::rel(0x80B7_1594usize), local_74);
    write_u32(platform::rel(0x80B7_1598usize), local_78);
    write_u32(platform::rel(0x80B7_159Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1570u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_1560u32), local_78, local_74, local_88, local_84, local_80);
    let global_55 = read_u32(platform::rel(0x80B4_58F8usize));
    let global_56 = read_u32(platform::rel(0x80B4_58FCusize));
    let global_57 = read_u32(platform::rel(0x80B4_5900usize));
    let global_58 = read_u32(platform::rel(0x80B4_5904usize));
    let global_59 = read_u32(platform::rel(0x80B4_5908usize));
    let global_60 = read_u32(platform::rel(0x80B4_590Cusize));
    let global_61 = read_u32(platform::rel(0x80B4_5910usize));
    let global_62 = read_u32(platform::rel(0x80B4_5914usize));
    let global_63 = read_u32(platform::rel(0x80B4_5918usize));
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
    method_call(platform::rel(0x80B7_15B0u32), platform::rel(0x80B4_5A2Cu32), platform::rel(0x80B4_5910u32), global_62, global_61, global_60, global_59, global_58);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_15B0usize), platform::rel(0x80B4_5AB8u32));
    write_u32(platform::rel(0x80B7_15BCusize), local_68);
    write_u32(platform::rel(0x80B7_15C0usize), local_6c);
    write_u32(platform::rel(0x80B7_15C4usize), local_70);
    write_u32(platform::rel(0x80B7_15C8usize), local_5c);
    write_u32(platform::rel(0x80B7_15CCusize), local_60);
    write_u32(platform::rel(0x80B7_15D0usize), local_64);
    write_u32(platform::rel(0x80B7_15D4usize), local_50);
    write_u32(platform::rel(0x80B7_15D8usize), local_54);
    write_u32(platform::rel(0x80B7_15DCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_15B0u32), platform::rel(0x80A5_4C00u32), platform::rel(0x80B7_15A0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_64 = read_u32(platform::rel(0x80B4_591Cusize));
    let global_65 = read_u32(platform::rel(0x80B4_5920usize));
    let global_66 = read_u32(platform::rel(0x80B4_5924usize));
    let global_67 = read_u32(platform::rel(0x80B4_5928usize));
    let global_68 = read_u32(platform::rel(0x80B4_592Cusize));
    let global_69 = read_u32(platform::rel(0x80B4_5930usize));
    let global_70 = read_u32(platform::rel(0x80B4_5934usize));
    let global_71 = read_u32(platform::rel(0x80B4_5938usize));
    let global_72 = read_u32(platform::rel(0x80B4_593Cusize));
    write_u32(stack + 0x24, global_64);
    write_u32(stack + 0x28, global_65);
    write_u32(stack + 0x2C, global_66);
    write_u32(stack + 0x30, global_67);
    write_u32(stack + 0x34, global_68);
    write_u32(stack + 0x38, global_69);
    write_u32(stack + 0x3C, global_70);
    write_u32(stack + 0x40, global_71);
    write_u32(stack + 0x44, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_4CD0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B4_5934u32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_15ECu32), platform::rel(0x80B4_5A48u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_15F8usize), local_44);
    write_u32(platform::rel(0x80B7_15FCusize), local_48);
    write_u32(platform::rel(0x80B7_1600usize), local_4c);
    write_u32(platform::rel(0x80B7_1604usize), local_38);
    write_u32(platform::rel(0x80B7_1608usize), local_3c);
    write_u32(platform::rel(0x80B7_160Cusize), local_40);
    write_u32(platform::rel(0x80B7_1610usize), local_2c);
    write_u32(platform::rel(0x80B7_1614usize), local_30);
    write_u32(platform::rel(0x80B7_1618usize), local_34);
    write_u32(platform::rel(0x80B7_15ECusize), platform::rel(0x80B4_5A84u32));
    write_u32(platform::rel(0x80B7_161Cusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_15ECu32), platform::rel(0x80A5_4C60u32), platform::rel(0x80B7_15E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_73 = read_u32(platform::rel(0x80B4_5940usize));
    let global_74 = read_u32(platform::rel(0x80B4_5944usize));
    let global_75 = read_u32(platform::rel(0x80B4_5948usize));
    let global_76 = read_u32(platform::rel(0x80B4_594Cusize));
    let global_77 = read_u32(platform::rel(0x80B4_5950usize));
    let global_78 = read_u32(platform::rel(0x80B4_5954usize));
    let global_79 = read_u32(platform::rel(0x80B4_5958usize));
    let global_80 = read_u32(platform::rel(0x80B4_595Cusize));
    let global_81 = read_u32(platform::rel(0x80B4_5960usize));
    write_u32(stack, global_73);
    write_u32(stack + 4, global_74);
    write_u32(stack + 8, global_75);
    write_u32(stack + 0xC, global_76);
    write_u32(stack + 0x10, global_77);
    write_u32(stack + 0x14, global_78);
    write_u32(stack + 0x18, global_79);
    write_u32(stack + 0x1C, global_80);
    write_u32(stack + 0x20, global_81);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_4CC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B4_5958u32), global_80, global_79, global_78, global_77, global_76, global_75, global_74);
    call2(0x8015_F7C0, platform::rel(0x80B7_162Cu32), platform::rel(0x80B4_5A68u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1638usize), local_20);
    write_u32(platform::rel(0x80B7_163Cusize), local_24);
    write_u32(platform::rel(0x80B7_1640usize), local_28);
    write_u32(platform::rel(0x80B7_1644usize), local_14);
    write_u32(platform::rel(0x80B7_1648usize), local_18);
    write_u32(platform::rel(0x80B7_164Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1650usize), local_8);
    write_u32(platform::rel(0x80B7_1654usize), local_c);
    write_u32(platform::rel(0x80B7_1658usize), local_10);
    write_u32(platform::rel(0x80B7_162Cusize), platform::rel(0x80B4_5A84u32));
    write_u32(platform::rel(0x80B7_165Cusize), result_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B7_162Cu32), platform::rel(0x80A5_4C60u32), platform::rel(0x80B7_1620u32), local_c, local_8, local_1c, local_18, local_14);
    result_20
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A54CE0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a54dc0_80a54ce0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_4DC0usize), field_30);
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
/// - Address: `0x80A54F30` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a54f30(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A55050` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80a55220_80a55050(this: usize) -> u32 {
    call1(platform::rel(0x80A5_5220usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_CE60usize));
    write_u8(this + 0x36D, 2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, 0x8035_8084);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80A550C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_10_80a550c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A551E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a551e0() -> u32 {
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80A551F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_80a551f0(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55200` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55210` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55210() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A55330` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80a55330(arg3: u32, arg4: u32) {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A553C0` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80a555b0_80a553c0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_5DB8usize));
    let global_2 = read_u32(platform::rel(0x80B4_5DBCusize));
    let global_3 = read_u32(platform::rel(0x80B4_5DC0usize));
    let global_4 = read_u32(platform::rel(0x80B4_5DC4usize));
    let global_5 = read_u32(platform::rel(0x80B4_5DC8usize));
    let global_6 = read_u32(platform::rel(0x80B4_5DCCusize));
    let global_7 = read_u32(platform::rel(0x80B4_5DD0usize));
    let global_8 = read_u32(platform::rel(0x80B4_5DD4usize));
    let global_9 = read_u32(platform::rel(0x80B4_5DD8usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A5_55B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_5DD0u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_166Cu32), platform::rel(0x80B4_5DDCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1678usize), local_20);
    write_u32(platform::rel(0x80B7_167Cusize), local_24);
    write_u32(platform::rel(0x80B7_1680usize), local_28);
    write_u32(platform::rel(0x80B7_1684usize), local_14);
    write_u32(platform::rel(0x80B7_1688usize), local_18);
    write_u32(platform::rel(0x80B7_168Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1690usize), local_8);
    write_u32(platform::rel(0x80B7_1694usize), local_c);
    write_u32(platform::rel(0x80B7_1698usize), local_10);
    write_u32(platform::rel(0x80B7_166Cusize), platform::rel(0x80B4_5DFCu32));
    write_u32(platform::rel(0x80B7_169Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80B7_166Cu32), platform::rel(0x80A5_5550u32), platform::rel(0x80B7_1660u32), platform::rel(0x80B4_5DFCu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A554F0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a554f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A555C0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a556a0_80a555c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_56A0usize), field_30);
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
/// - Address: `0x80A55810` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a55810(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x80A55900` (`d_enemiesNP`), 100 bytes.
pub unsafe fn call_8016c890_80a55900(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    if field_4 & 0xF == 0 {
        let global = read_f32(platform::rel(0x80B2_CE68usize));
        let global_2 = read_f32(platform::rel(0x80B2_CE6Cusize));
        write_f32(stack, global);
        write_f32(stack + 4, global);
        write_f32(stack + 8, global_2);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32) -> u32);
        method_call(platform::rel(0x80B4_5E74u32), 0, stack as u32, 0, 0, global);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A55970` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a55970() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A55980` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a55980() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A55990` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a55990() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A559A0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80069060_80a559a0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A55A10` (`d_enemiesNP`), 276 bytes.
pub unsafe fn create_80a55a10() -> u32 {
    let result = call1(0x8016_28C0, 0x850);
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
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_6114u32));
    }
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A55B30` (`d_enemiesNP`), 160 bytes.
pub unsafe fn test_state_80a55b30(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_CE74usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let global_2 = read_f32(platform::rel(0x80B2_CE70usize));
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

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A55BD0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80a55bd0(this: usize) -> f32 {
    let field_714 = u32::from(read_u8(this + 0x714));
    let global = read_f32(platform::rel(0x80B2_CE80usize));
    let field_7f4d3188 = read_f32(((field_714 << 2).wrapping_add(platform::rel(0x80B2_CE78u32))) as usize);
    write_f32(this + 0xE8, field_7f4d3188);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4d3188
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80A55C00` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_800b2ee0_80a55c00(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 8);
    let field_7f4d3178 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_CE88u32))) as usize);
    write_u32(this + 0x6E0, field_7f4d3178.wrapping_add(0x3C));
    field_7f4d3178
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80A55C50` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_800b2ee0_80a55c50(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 7);
    if result == 0 {
        let global = read_f32(platform::rel(0x80B2_CEA8usize));
        write_f32(this + 0xEC, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_CEACusize));
        write_f32(this + 0xEC, global_2);
    }
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55D00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55d00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55D10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55d10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55D20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55d20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A55D30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a55d30() {
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A55D40` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_0_80a55d40(this: usize) {
    let global = read_f32(platform::rel(0x80B2_CE80usize));
    write_f32(this, global);
    write_f32(this + 4, global);
    write_f32(this + 8, global);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A55D60` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a55d60() -> f32 {
    let global = read_f32(platform::rel(0x80B2_CE80usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A55D70` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a55d70() -> f32 {
    let global = read_f32(platform::rel(0x80B2_CEB0usize));
    global
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A55D80` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_80a55d80(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC));
    call4(0x8019_7F00, global, 0x1EA, stack as u32, 0);
    let result_3 = call1(platform::rel(0x80A5_5CB0usize), arg3);
    result_3
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A55E20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a55e20() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A55E30` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80a55e30(this: usize, arg4: u32) {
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
/// - Address: `0x80A55F00` (`d_enemiesNP`), 360 bytes.
pub unsafe fn create_80a55f00() -> u32 {
    let result = call1(0x8016_28C0, 0x2490);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_64A8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_64A8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        call5(0x802D_C9A0, result.wrapping_add(0x550), 0x8008_C200, 0x8008_C260, 0xA4, 0x28);
        call5(0x802D_C9A0, result.wrapping_add(0x1EF0), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 0x28);
        call1(0x802D_7AA0, result.wrapping_add(0x20D0));
        write_u32(result.wrapping_add(0x21E4) as usize, 0);
        write_u32(result.wrapping_add(0x21E8) as usize, 0);
        write_u8(result.wrapping_add(0x21EC) as usize, 0);
        write_u8(result.wrapping_add(0x21ED) as usize, 0);
        write_u32(result.wrapping_add(0x21F0) as usize, 0);
        write_u32(result.wrapping_add(0x21F4) as usize, 0);
        write_u32(result.wrapping_add(0x20D0) as usize, 0x8032_989C);
        let object_20d0 = read_u32(result.wrapping_add(0x20D0) as usize) as usize;
        let method_2 = read_u32(object_20d0 + 0x98) as usize;
        call1(method_2, result.wrapping_add(0x20D0));
        call1(0x802D_7AA0, result.wrapping_add(0x2208));
        write_u32(result.wrapping_add(0x231C) as usize, 0);
        write_u32(result.wrapping_add(0x2320) as usize, 0);
        write_u8(result.wrapping_add(0x2324) as usize, 0);
        write_u8(result.wrapping_add(0x2325) as usize, 0);
        write_u32(result.wrapping_add(0x2328) as usize, 0);
        write_u32(result.wrapping_add(0x232C) as usize, 0);
        write_u32(result.wrapping_add(0x2208) as usize, 0x8032_989C);
        let object_2208 = read_u32(result.wrapping_add(0x2208) as usize) as usize;
        let method = read_u32(object_2208 + 0x98) as usize;
        call1(method, result.wrapping_add(0x2208));
        call1(0x802D_7AA0, result.wrapping_add(0x2340));
        write_u32(result.wrapping_add(0x2454) as usize, 0);
        write_u32(result.wrapping_add(0x2458) as usize, 0);
        write_u8(result.wrapping_add(0x245C) as usize, 0);
        write_u8(result.wrapping_add(0x245D) as usize, 0);
        write_u32(result.wrapping_add(0x2460) as usize, 0);
        write_u32(result.wrapping_add(0x2464) as usize, 0);
        write_u32(result.wrapping_add(0x2340) as usize, 0x8032_989C);
        let object_2340 = read_u32(result.wrapping_add(0x2340) as usize) as usize;
        let method_3 = read_u32(object_2340 + 0x98) as usize;
        call1(method_3, result.wrapping_add(0x2340));
    }
    result
}

/// Calls `0x80095240`.
///
/// # Original (untabled)
/// - Address: `0x80A56320` (`d_enemiesNP`), 44 bytes.
pub unsafe fn forward_to_80095240_80a56320(arg3: u32) -> u32 {
    let result = call1(0x8009_5240, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A56350` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80a56b10_80a56350(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A5_6B10usize), this as u32);
    call1(platform::rel(0x80A5_6620usize), this as u32);
    call1(platform::rel(0x80A5_6560usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A563C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a563c0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A563F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a563f0() {
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80A56600` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_3f4_80a56600(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, object_4 as u32, arg3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A56900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a56900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A56910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a56910() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56DC0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56dc0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56DD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56dd0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56DE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56de0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56DF0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56df0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56E00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56e00() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56E10` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56e10() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A56E20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a56e20() -> u32 {
    0
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A56E30` (`d_enemiesNP`), 344 bytes.
pub unsafe fn step_through_8016d4b0_80a56e30(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x20D0) as u32) != 0 {
            if ((this + 0x2340) as u32) != 0 {
                if ((this + 0x2340) as u32) != 0 {
                    write_u32(this + 0x2340, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x2340) as u32, 0x8032_9958);
                    if ((this + 0x2340) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x2340) as u32, 0);
                    }
                }
            }
            if ((this + 0x2208) as u32) != 0 {
                if ((this + 0x2208) as u32) != 0 {
                    write_u32(this + 0x2208, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x2208) as u32, 0x8032_9958);
                    if ((this + 0x2208) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x2208) as u32, 0);
                    }
                }
            }
            if ((this + 0x20D0) as u32) != 0 {
                if ((this + 0x20D0) as u32) != 0 {
                    write_u32(this + 0x20D0, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x20D0) as u32, 0x8032_9958);
                    if ((this + 0x20D0) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x20D0) as u32, 0);
                    }
                }
            }
        }
        call4(0x802D_CA98, (this + 0x1EF0) as u32, platform::rel(0x80A0_0200u32), 0xC, 0x28);
        call4(0x802D_CA98, (this + 0x550) as u32, 0x8008_C260, 0xA4, 0x28);
        call2(0x8016_A340, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A56F90` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a56f90() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_6728usize));
    let global_2 = read_u32(platform::rel(0x80B4_6734usize));
    let global_3 = read_u32(platform::rel(0x80B4_672Cusize));
    let global_4 = read_u32(platform::rel(0x80B4_6730usize));
    let global_5 = read_u32(platform::rel(0x80B4_6738usize));
    let global_6 = read_u32(platform::rel(0x80B4_673Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_6740usize));
    let global_8 = read_u32(platform::rel(0x80B4_6744usize));
    let global_9 = read_u32(platform::rel(0x80B4_6748usize));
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
    method_call(platform::rel(0x80B7_16B0u32), platform::rel(0x80B4_674Cu32), platform::rel(0x80B4_6740u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_16B0usize), platform::rel(0x80B4_6768u32));
    write_u32(platform::rel(0x80B7_16BCusize), local_20);
    write_u32(platform::rel(0x80B7_16C0usize), local_24);
    write_u32(platform::rel(0x80B7_16C4usize), local_28);
    write_u32(platform::rel(0x80B7_16C8usize), local_14);
    write_u32(platform::rel(0x80B7_16CCusize), local_18);
    write_u32(platform::rel(0x80B7_16D0usize), local_1c);
    write_u32(platform::rel(0x80B7_16D4usize), local_8);
    write_u32(platform::rel(0x80B7_16D8usize), local_c);
    write_u32(platform::rel(0x80B7_16DCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_16B0u32), platform::rel(0x80A5_70A0u32), platform::rel(0x80B7_16A0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A57100` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a57100(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A57190` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a57190(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A57580` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a57580(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A57D50` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_80a58290_80a57d50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A5_8290usize), this as u32);
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        call1(platform::rel(0x80A5_84E0usize), this as u32);
    }
    call1(platform::rel(0x80A5_8610usize), this as u32);
    call1(platform::rel(0x80A5_81E0usize), this as u32);
    call1(platform::rel(0x80A5_8360usize), this as u32);
    call1(platform::rel(0x80A5_8410usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A57F20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a57f20() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x80A57F30` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_98_80a57f30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    1
}

/// Calls the virtual method in slot `+0xA8`.
///
/// # Original (untabled)
/// - Address: `0x80A58650` (`d_enemiesNP`), 280 bytes.
pub unsafe fn call_slot_a8_80a58650(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xA8) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let global = read_f32(platform::rel(0x80B2_CFBCusize));
    let global_2 = read_f32(platform::rel(0x80B7_16E0usize));
    let global_3 = read_f32(platform::rel(0x80B7_16E8usize));
    let global_4 = read_f32(platform::rel(0x80B7_16E4usize));
    let global_5 = read_f32(platform::rel(0x80B7_16F4usize));
    let global_6 = read_f32(platform::rel(0x80B7_16F0usize));
    let global_7 = read_f32(platform::rel(0x80B7_16ECusize));
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global_4);
    write_f32(stack + 0x20, global_3);
    write_f32(stack + 0xC, global_7);
    write_f32(stack + 0x10, global_6);
    write_f32(stack + 0x14, global_5);
    if result < global {
        write_f32(stack + 0x1C, (f64::from(global_4) * f64::from(result)) as f32);
        write_f32(stack + 0x18, (f64::from(global_2) * f64::from(result)) as f32);
        write_f32(stack + 0x20, (f64::from(global_3) * f64::from(result)) as f32);
        write_f32(stack + 0xC, (f64::from(global_7) * f64::from(result)) as f32);
        write_f32(stack + 0x10, (f64::from(global_6) * f64::from(result)) as f32);
        write_f32(stack + 0x14, (f64::from(global_5) * f64::from(result)) as f32);
    }
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
    let local_28 = read_f32(stack + 0x20);
    write_f32(this + 0xDC, local_20);
    let local_14 = read_f32(stack + 0xC);
    let local_18 = read_f32(stack + 0x10);
    let local_1c = read_f32(stack + 0x14);
    write_f32(this + 0xE0, local_24);
    write_f32(this + 0xE4, local_28);
    write_f32(this + 0xA08, local_14);
    write_f32(this + 0xA0C, local_18);
    write_f32(this + 0xA10, local_1c);
    write_f32(this + 0xC68, local_14);
    write_f32(this + 0xC6C, local_18);
    write_f32(this + 0xC70, local_1c);
    write_f32(this + 0xEC8, local_14);
    write_f32(this + 0xECC, local_18);
    write_f32(this + 0xED0, local_1c);
    write_f32(this + 0x1128, local_14);
    write_f32(this + 0x112C, local_18);
    write_f32(this + 0x1130, local_1c);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, local_1c);
    platform::rel(0x80B7_16ECu32)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A58770` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_800e20a0_80a58770(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    if (field_0 as i8 as u32) <= 3 {
        let global = read_f32(0x8042_CC88);
        let global_2 = read_f32(0x8042_CC8C);
        let global_3 = read_u32(0x8042_A050);
        let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(global_3, this as u32, 1, field_0 as i8 as u32, global, global_2);
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_19C8u32));
    1
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A58B70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a58b70(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A58B80` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_8006cde0_80a58b80(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_dc = read_f32(this + 0xDC);
    let field_788 = read_f32(this + 0x788);
    let field_e0 = read_f32(this + 0xE0);
    let field_78c = read_f32(this + 0x78C);
    let field_e4 = read_f32(this + 0xE4);
    let field_790 = read_f32(this + 0x790);
    write_f32(this + 0xDC, fsubs(f64::from(field_dc), f64::from(field_788)));
    write_f32(this + 0xE0, fsubs(f64::from(field_e0), f64::from(field_78c)));
    write_f32(this + 0xE4, fsubs(f64::from(field_e4), f64::from(field_790)));
    let global = read_f32(platform::rel(0x80B7_16E0usize));
    if !(fsubs(f64::from(field_dc), f64::from(field_788)) < global) {
        let global_2 = read_f32(platform::rel(0x80B7_16E4usize));
        if !(fsubs(f64::from(field_e0), f64::from(field_78c)) < global_2) {
            return platform::rel(0x80B7_16E0u32);
        }
    }
    let global_3 = read_f32(platform::rel(0x80B7_16E0usize));
    write_f32(this + 0xDC, global_3);
    let global_4 = read_f32(platform::rel(0x80B7_16E4usize));
    write_f32(this + 0xE0, global_4);
    let global_5 = read_f32(platform::rel(0x80B7_16E8usize));
    write_f32(this + 0xE4, global_5);
    platform::rel(0x80B7_16E0u32)
}

/// Stores 6 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A58C30` (`d_enemiesNP`), 60 bytes.
pub unsafe fn copy_into_e8_80a58c30(this: usize) {
    let field_1154 = read_u32(this + 0x1154);
    let global = read_f32(platform::rel(0x80B2_CF08usize));
    write_f32(this + 0xE8, global);
    write_u32(this + 0x1154, field_1154.wrapping_sub(1));
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    if (field_1154.wrapping_sub(1) as i32) > 0 {
        write_u16(this + 0x500, 0x10);
        return;
    }
    write_u16(this + 0x500, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A58C70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a58c70() {
}

/// Stores 8 fields, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80A58D10` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_500_80a58d10(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_CF08usize));
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x80B2_D014usize));
    write_u16(this + 0x500, 0x3C);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114C, field_ac);
    write_u16(this + 0x1144, 0);
    write_u16(this + 0x1146, 0x800);
    write_f32(this + 0x1148, global_2);
    field_ac
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A58D60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a58d60() {
}

/// Calls `0x80167B40`.
///
/// # Original (untabled)
/// - Address: `0x80A58F60` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80167b40_80a58f60(this: usize) -> u32 {
    write_u32(this + 0x1150, 1);
    let global = read_f32(platform::rel(0x80B2_CFBCusize));
    let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x60C) as u32, 0, global);
    result
}

/// Stores 3 fields, starting at `+0x788`.
///
/// # Original (untabled)
/// - Address: `0x80A59060` (`d_enemiesNP`), 76 bytes.
pub unsafe fn copy_into_788_80a59060(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B7_16E0usize));
    let global_2 = read_f32(platform::rel(0x80B2_D02Cusize));
    let global_3 = read_f32(platform::rel(0x80B2_CFA0usize));
    let global_4 = read_f32(platform::rel(0x80B2_CFA4usize));
    let global_5 = read_f32(platform::rel(0x80B2_CF08usize));
    write_f32(this + 0x788, (f64::from(fsubs(f64::from(global_3), f64::from(global))) / f64::from(global_2)) as f32);
    let global_6 = read_f32(platform::rel(0x80B7_16E4usize));
    write_f32(this + 0x790, global_5);
    write_f32(this + 0x78C, (f64::from(fsubs(f64::from(global_4), f64::from(global_6))) / f64::from(global_2)) as f32);
    fsubs(f64::from(global_4), f64::from(global_6))
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A590B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a590b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A591D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a591d0() {
}

/// Calls `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80A591E0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_80064d10_80a591e0(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let result = call2(0x8006_4D10, this as u32, 1);
    result
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A59200` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80a59200(this: usize) {
    let global = read_f32(platform::rel(0x80B2_CF08usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x102, 0x8000);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59220` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59220() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A59300` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80a59300(this: usize) {
    let global = read_f32(platform::rel(0x80B2_CF08usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A594E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a594e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59790` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59790() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59930` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59930() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59AD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59ad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59D30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59d30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A59EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a59ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5A190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5a190() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A5A1A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a5a1a0() -> u32 {
    0
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A5A1B0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a5a1b0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    0
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5A1E0` (`d_enemiesNP`), 368 bytes.
pub unsafe fn step_through_8016d4b0_80a5a1e0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x13A8) as u32) != 0 {
            write_u32(this + 0x13A8, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x13A8) as u32, 0x8032_9958);
            if ((this + 0x13A8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x13A8) as u32, 0);
            }
        }
        if ((this + 0x1280) as u32) != 0 {
            write_u32(this + 0x1280, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x1280) as u32, 0x8032_9958);
            if ((this + 0x1280) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x1280) as u32, 0);
            }
        }
        if ((this + 0x1158) as u32) != 0 {
            write_u32(this + 0x1158, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x1158) as u32, 0x8032_9958);
            if ((this + 0x1158) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x1158) as u32, 0);
            }
        }
        call4(0x802D_CA98, (this + 0x7B8) as u32, platform::rel(0x80A5_74C0u32), 0x260, 4);
        call4(0x802D_CA98, (this + 0x638) as u32, platform::rel(0x80A0_0240u32), 8, 0x29);
        call2(0x8016_76A0, (this + 0x60C) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x5DC) as u32, 0xFFFF_FFFF);
        if ((this + 0x5A0) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x5A0) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x560) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x540) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80A5AF00` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a5afe0_80a5af00(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_AFE0usize), field_30);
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
/// - Address: `0x80A5B150` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a5b150(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5B280` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_80a5b700_80a5b280(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x5B0, field_4 & 0xF);
    call1(platform::rel(0x80A5_B700usize), this as u32);
    let field_5b0 = read_u32(this + 0x5B0);
    let global = read_f32(platform::rel(0x80B2_D09Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_D0A0usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    if field_5b0 == 0 {
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D054u32), global);
    } else {
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D078u32), global);
    }
    let global_3 = read_f32(platform::rel(0x80B2_D0A4usize));
    let global_4 = read_f32(platform::rel(0x80B2_D0A8usize));
    let global_5 = read_f32(platform::rel(0x80B2_D0ACusize));
    let global_6 = read_f32(platform::rel(0x80B2_D09Cusize));
    write_u8(this + 0x1E6, 3);
    write_f32(this + 0x188, global_3);
    write_f32(this + 0x18C, global_4);
    write_f32(this + 0x190, global_5);
    write_f32(this + 0x194, global_6);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, global_5, global_4, global_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_1A88u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5B370` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80a5b620_80a5b370(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_584 = read_u32(this + 0x584) as usize;
    let method_2 = read_u32(object_584 + 0x14) as usize;
    call1(method_2, (this + 0x584) as u32);
    call1(platform::rel(0x80A5_B620usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A5B3E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a5b3e0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A5B410` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a5b410() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5B490` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80a5b490(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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

/// Calls `0x80A5B420`.
///
/// # Original (untabled)
/// - Address: `0x80A5B500` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80a5b420_80a5b500(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A5_B420usize), arg3, arg5);
    1
}

/// Calls `0x80654700`.
///
/// # Original (untabled)
/// - Address: `0x80A5B530` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_80654700_80a5b530(_arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x1A2 {
        call1(platform::rel(0x8065_4700usize), object_4 as u32);
        chosen = 0;
    } else {
        chosen = 1;
    }
    chosen
}

/// Calls `0x80A5B420`.
///
/// # Original (untabled)
/// - Address: `0x80A5B570` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80a5b420_80a5b570(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A5_B420usize), arg3, arg5);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5B5A0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80a5b5a0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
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
/// - Address: `0x80A5B850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5b850() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5B860` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5b860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5B870` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5b870() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5B880` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_801676a0_80a5b880(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x584), 0xFFFF_FFFF);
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
/// - Address: `0x80A5BA70` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a5ba70(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A5BB00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a5bb00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A5BCC0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_0_80a5bcc0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_D0C4usize));
    write_u32(this, 0);
    write_f32(this + 4, global);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A5BD40` (`d_enemiesNP`), 116 bytes.
pub unsafe fn destroy_80a5bd40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x80A5_BCE0u32), 8, 6);
        call2(0x8019_7380, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A5BDC0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn destroy_80a5bdc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x80A5_BCE0u32), 8, 6);
                call2(0x8019_7380, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5BE40` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80077810_80a5be40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_4 = read_u32(this + 4);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0x678, field_4 & 0xF);
    write_u32(stack + 4, fctiwz(field_ac));
    write_u32(stack + 0xC, fctiwz(-field_b0));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    write_f32(this + 0x668, field_ac);
    write_f32(this + 0x66C, field_b0);
    write_f32(this + 0x670, field_b4);
    let global = read_u32(0x8042_9DD0);
    let global_2 = u32::from(read_u8(0x8042_9D28));
    let method_call = platform::guest_fn!(0x8007_7810, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(global, local_c & 0xFFFF, local_14 & 0xFFFF, global_2, 0.0, field_b4, field_b0, field_ac);
    let chosen: u32;
    if result != 0 {
        let pointer = read_u32(0x8042_9D14) as usize;
        let field_0 = u32::from(read_u8(pointer));
        write_u8(pointer, (field_0 | 1) as u8);
        chosen = 2;
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_D0C4usize));
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
        call1(platform::rel(0x80A5_C0C0usize), this as u32);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_D0CCu32));
        call1(0x8008_C330, (this + 0x148) as u32);
        let global_4 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x1E8, global_4 as u8);
        write_u8(this + 0x36D, 3);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_1AC8u32));
        chosen = 1;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5BF60` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a5bf60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5BFB0` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_80064af0_80a5bfb0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x18, field_b0);
    write_f32(stack + 0x1C, field_b4);
    let field_674 = read_f32(this + 0x674);
    write_f32(stack + 0x18, fadds(f64::from(field_b0), f64::from(field_674)));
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
/// - Address: `0x80A5C0B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a5c0b0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5C2C0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8008c380_80a5c2c0(arg3: u32, arg4: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    call5(0x8016_C890, platform::rel(0x80B4_7490u32), 0, arg3.wrapping_add(0xAC), 0, 0);
    let result_3 = call1(0x8015_0680, arg4);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5C320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5c320() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5C330` (`d_enemiesNP`), 328 bytes.
pub unsafe fn step_through_800b3540_80a5c330(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_D120usize));
    let field_b0 = read_f32(arg4 + 0xB0);
    let field_1564 = read_u32(arg4 + 0x1564);
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_ac = read_f32(arg4 + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 8, field_b4);
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global)));
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(arg4 as u32, arg4 as u32, platform::rel(0x80B3_0000u32), field_1564, field_b4, field_b0, field_ac);
    let field_0 = u32::from(read_u8(result as usize));
    let field_7f4d2f00 = read_u32(((field_1564.wrapping_sub(1) << 2).wrapping_add(platform::rel(0x80B2_D100u32))) as usize);
    call4(0x800B_3540, stack as u32, field_7f4d2f00, field_0 as i8 as u32, 0);
    let global_2 = u32::from(read_u8(platform::rel(0x80B7_1B0Cusize)));
    if (global_2 as i8 as u32) == 0 {
        write_u32(platform::rel(0x80B7_1AF8usize), 0x25F);
        write_u32(platform::rel(0x80B7_1AFCusize), 0x260);
        write_u32(platform::rel(0x80B7_1B00usize), 0x261);
        write_u32(platform::rel(0x80B7_1B04usize), 0x262);
        write_u32(platform::rel(0x80B7_1B08usize), 0x263);
        write_u8(platform::rel(0x80B7_1B0Cusize), 1);
    }
    let field_66c = read_f32(this + 0x66C);
    let field_668 = read_f32(this + 0x668);
    let global_3 = read_u32(0x8042_9DD0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u32(stack + 0x14, fctiwz(field_668));
    write_u32(stack + 0x1C, fctiwz(-field_66c));
    let local_1c = read_u32(stack + 0x14);
    let local_24 = read_u32(stack + 0x1C);
    call4(0x8007_77B0, global_3, local_1c & 0xFFFF, local_24 & 0xFFFF, field_38f);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x24) as usize;
    let field_7f48e508 = read_u32(((field_1564.wrapping_sub(1) << 2).wrapping_add(platform::rel(0x80B7_1AF8u32))) as usize);
    call3(method_2, (this + 0x5BC) as u32, field_7f48e508, 0);
    call1(0x8016_2510, this as u32);
    1
}

/// Calls `0x80197650`.
///
/// # Original (untabled)
/// - Address: `0x80A5C480` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80197650_80a5c480(arg3: u32) -> u32 {
    let result = call1(0x8019_7650, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5C490` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5c490() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5C4A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5c4a0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A5C570` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a5c570() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5C580` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5c580() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5C590` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5c590() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5C5A0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_802dca98_80a5c5a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5BC) != 0 {
            if arg3.wrapping_add(0x5BC) != 0 {
                if arg3.wrapping_add(0x5BC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x630), platform::rel(0x80A5_BCE0u32), 8, 6);
                    call2(0x8019_7380, arg3.wrapping_add(0x5BC), 0);
                }
            }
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

/// Calls `0x801977A0`.
///
/// # Original (untabled)
/// - Address: `0x80A5C820` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_801977a0_80a5c820(arg3: u32) -> u32 {
    let result = call1(0x8019_77A0, arg3);
    result
}

/// Calls `0x80197A70`.
///
/// # Original (untabled)
/// - Address: `0x80A5C830` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80197a70_80a5c830(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_7A70, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Calls `0x801978F0`.
///
/// # Original (untabled)
/// - Address: `0x80A5C840` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_801978f0_80a5c840(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_78F0, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5D0A0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a5d0a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_77B8usize));
    let global_2 = read_u32(platform::rel(0x80B4_77C4usize));
    let global_3 = read_u32(platform::rel(0x80B4_77BCusize));
    let global_4 = read_u32(platform::rel(0x80B4_77C0usize));
    let global_5 = read_u32(platform::rel(0x80B4_77C8usize));
    let global_6 = read_u32(platform::rel(0x80B4_77CCusize));
    let global_7 = read_u32(platform::rel(0x80B4_77D0usize));
    let global_8 = read_u32(platform::rel(0x80B4_77D4usize));
    let global_9 = read_u32(platform::rel(0x80B4_77D8usize));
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
    method_call(platform::rel(0x80B7_1AC8u32), platform::rel(0x80B4_77DCu32), platform::rel(0x80B4_77D0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1AC8usize), platform::rel(0x80B4_77F8u32));
    write_u32(platform::rel(0x80B7_1AD4usize), local_20);
    write_u32(platform::rel(0x80B7_1AD8usize), local_24);
    write_u32(platform::rel(0x80B7_1ADCusize), local_28);
    write_u32(platform::rel(0x80B7_1AE0usize), local_14);
    write_u32(platform::rel(0x80B7_1AE4usize), local_18);
    write_u32(platform::rel(0x80B7_1AE8usize), local_1c);
    write_u32(platform::rel(0x80B7_1AECusize), local_8);
    write_u32(platform::rel(0x80B7_1AF0usize), local_c);
    write_u32(platform::rel(0x80B7_1AF4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_1AC8u32), platform::rel(0x80A5_D1B0u32), platform::rel(0x80B7_1AB8u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5D210` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a5d210(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A5D2A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a5d2a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5D3F0` (`d_enemiesNP`), 412 bytes.
pub unsafe fn step_through_80a5d590_80a5d3f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x634, field_4 & 1);
    call1(platform::rel(0x80A5_D590usize), this as u32);
    let field_4_2 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_D198usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    if (field_4_2 >> 8) & 1 != 0 {
        write_u8(this + 0x348, 0);
    } else {
        let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        write_u8(this + 0x348, result_2 as u8);
    }
    let field_634 = read_u32(this + 0x634);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_2 = read_f32(platform::rel(0x80B2_D19Cusize));
    let field_0 = read_u16(((field_348 << 1).wrapping_add((field_634 << 2).wrapping_add(platform::rel(0x80B2_D190u32)))) as usize) as i16 as u32;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x80B2_D1A0usize));
    write_u16(this + 0x102, field_0 as u16);
    write_u32(this + 0x5EC, field_348);
    write_f32(this + 0x5F0, field_ac);
    write_f32(this + 0x5F4, field_b0);
    write_f32(this + 0x5F8, field_b4);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_D154u32), 0, platform::rel(0x80B2_D160u32), field_348, global_2, field_b4, field_b0, field_ac);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_D16Cu32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_634_2 = read_u32(this + 0x634);
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(platform::rel(0x80B2_D1A4usize));
    let global_6 = read_f32(0x8042_BB0C);
    write_f32(stack, global_6);
    write_f32(stack + 4, global_6);
    write_f32(stack + 8, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(stack + 0xC, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(this + 0x338, global_6);
    write_f32(this + 0x33C, global_6);
    write_f32(this + 0x340, fadds(f64::from(global_5), f64::from(global_4)));
    write_f32(this + 0x344, fadds(f64::from(global_5), f64::from(global_4)));
    write_u8(this + 0x36D, 2);
    write_u16(this + 0x660, 0xCB2);
    if field_634_2 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_1B20u32), global_5, global_6);
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_1BE0u32), global_5, global_6);
    }
    call1(platform::rel(0x80A5_D770usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5D6D0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a5d6d0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A5D720` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a5d720(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5D750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5d750() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A5D760` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a5d760() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5DA20` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8006ced0_80a5da20(arg3: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, (stack + 0xC) as u32, arg3);
    let local_14 = read_f32(stack + 0xC);
    call2(0x8006_CED0, stack as u32, arg3);
    let global = read_f32(platform::rel(0x80B2_D1A0usize));
    let pointer = read_u32(0x8042_9E00) as usize;
    let local_c = read_f32(stack + 4);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let chosen: u32;
    if fadds(f64::from(global), f64::from(local_14)) < field_38 {
        chosen = 0;
    } else {
        let chosen_2: u32;
        if fsubs(f64::from(local_14), f64::from(global)) > fadds(f64::from(field_38), f64::from(field_40)) {
            chosen_2 = 0;
        } else {
            let chosen_3: u32;
            if local_c > field_3c {
                chosen_3 = 0;
            } else {
                chosen_3 = ((u32::from(local_c < fsubs(f64::from(field_3c), f64::from(field_44)))).leading_zeros()) >> 5;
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
/// - Address: `0x80A5DDA0` (`d_enemiesNP`), 436 bytes.
pub unsafe fn step_through_800b8700_80a5dda0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x2C) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_1BE0u32));
    let chosen: u32;
    if result_2 != 0 {
        let global = read_f32(platform::rel(0x80B2_D1CCusize));
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B2_D1C8usize));
        let field_b4 = read_f32(this + 0xB4);
        let field_ac = read_f32(this + 0xAC);
        let global_3 = read_f32(platform::rel(0x80B2_D1D0usize));
        let global_4 = read_f32(platform::rel(0x80B2_D198usize));
        write_f32(stack + 0xC, field_ac);
        write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global)));
        write_f32(stack + 0x14, fadds(f64::from(global_2), f64::from(field_b4)));
        write_f32(stack, global_3);
        write_f32(stack + 4, global_4);
        write_f32(stack + 8, global);
        chosen = 1;
    } else {
        let global_5 = read_f32(platform::rel(0x80B2_D1C8usize));
        let field_b4_2 = read_f32(this + 0xB4);
        let field_b0_2 = read_f32(this + 0xB0);
        let global_6 = read_f32(platform::rel(0x80B2_D1CCusize));
        let global_7 = read_f32(platform::rel(0x80B2_D1D4usize));
        let field_ac_2 = read_f32(this + 0xAC);
        let global_8 = read_f32(platform::rel(0x80B2_D1D8usize));
        write_f32(stack + 0xC, field_ac_2);
        write_f32(stack + 0x10, fsubs(f64::from(field_b0_2), f64::from(global_6)));
        write_f32(stack + 0x14, fadds(f64::from(global_5), f64::from(field_b4_2)));
        write_f32(stack, global_7);
        write_f32(stack + 4, global_7);
        write_f32(stack + 8, global_8);
        chosen = 0;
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
    let global_9 = read_f32(platform::rel(0x80B2_D19Cusize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, chosen);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack + 0x28, local_8);
    write_f32(stack + 0x2C, local_c);
    write_f32(stack + 0x30, local_10);
    write_f32(stack + 0x34, global_9);
    write_f32(stack + 0x38, global_9);
    write_f32(stack + 0x3C, global_9);
    write_f32(stack + 0x40, global_9);
    write_f32(stack + 0x44, global_9);
    write_f32(stack + 0x48, global_9);
    write_f32(stack + 0x4C, global_9);
    write_f32(stack + 0x50, global_9);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, chosen, local_1c, local_18, local_14, local_10, local_c, local_8);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result_3
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5DF60` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_80064a30_80a5df60(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let result_2 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result_2 == 0 {
        let result_3 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
        chosen = result_3;
    } else {
        let chosen_2: u32;
        if result_2 == 1 {
            let global = read_f32(platform::rel(0x80B2_D1DCusize));
            let field_7fbd3e50 = read_f32(((((result & 0xFF).rotate_left(2)) & 0x3FC).wrapping_sub(0x7FBD_3E50)) as usize);
            let global_2 = read_f32(platform::rel(0x80B2_D1E0usize));
            write_f32(stack + 4, global_2);
            write_f32(stack, (f64::from(global) * f64::from(field_7fbd3e50)) as f32);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            let result_4 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, (f64::from(global) * f64::from(field_7fbd3e50)) as f32, global);
            chosen_2 = result_4;
        } else {
            let chosen_3: u32;
            if result_2 == 3 {
                let result_5 = call3(0x800A_1190, this as u32, object_4 as u32, 1);
                chosen_3 = result_5;
            } else {
                chosen_3 = result_2;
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
/// - Address: `0x80A5E060` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800964a0_80a5e060(arg3: u32, arg4: u32, arg5: usize) -> u32 {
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

/// Calls `0x800A0700`.
///
/// # Original (untabled)
/// - Address: `0x80A5E0F0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn call_800a0700_80a5e0f0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_630 = read_u32(this + 0x630);
    let field_0 = read_u32(object_4);
    if field_630 == field_0 {
        return 0;
    }
    let result = call5(0x800A_0700, this as u32, arg4, arg5 as u32, object_4 as u32, field_630);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A5E120` (`d_enemiesNP`), 116 bytes.
pub unsafe fn call_slot_d4_80a5e120(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        let object_4 = read_u32(arg5 + 4) as usize;
        let global = read_f32(platform::rel(0x80B2_D19Cusize));
        let field_e8 = read_f32(object_4 + 0xE8);
        if field_e8 >= global {
            write_u8(this + 0x480, 0);
        } else {
            write_u8(this + 0x480, 1);
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
        method_call(this as u32, 0x8035_8004, object_4 as u32, field_e8);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5E3D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5e3d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5E690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5e690() {
}

/// Writes fixed values, starting at `+0x5B8`.
///
/// # Original (untabled)
/// - Address: `0x80A5E8A0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_5b8_80a5e8a0(this: usize) {
    write_u8(this + 0x5B8, 1);
}

/// Writes fixed values, starting at `+0x660`.
///
/// # Original (untabled)
/// - Address: `0x80A5E8B0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_660_80a5e8b0(this: usize) {
    write_u16(this + 0x660, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5EAF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5eaf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5ED10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5ed10() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5ED20` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_801680e0_80a5ed20(this: usize) -> u32 {
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen: u32;
    if field_45d != 0 {
        let global = read_f32(platform::rel(0x80B2_D21Cusize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, global);
        chosen = 0x300;
    } else {
        chosen = 0x800;
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(chosen) as u16);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global_2 = read_f32(platform::rel(0x80B2_D198usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, global_2);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5EDC0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80a5e1a0_80a5edc0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_D1E0usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A5_E1A0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B4_78C8u32), 0, global);
    let result_2 = call1(0x800A_16A0, arg3);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A5EE10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5ee10() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5EE20` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_801680e0_80a5ee20(this: usize) -> u32 {
    let field_45d = u32::from(read_u8(this + 0x45D));
    if field_45d != 0 {
        let global = read_f32(platform::rel(0x80B2_D21Cusize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, global);
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_3 = call1(0x800A_1830, this as u32);
    result_3
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A5EEC0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a5eec0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_1B60u32));
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5EEE0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80166a70_80a5eee0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A5F530` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a5f610_80a5f530(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A5_F610usize), field_30);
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
/// - Address: `0x80A5F780` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a5f780(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80A5F900` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80a5f900(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5F930` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a5f930(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5F980` (`d_enemiesNP`), 332 bytes.
pub unsafe fn step_through_80064af0_80a5f980(this: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80B2_D238usize));
    let global_2 = read_f32(platform::rel(0x80B2_D23Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80B2_D238usize));
    let global_4 = read_f32(platform::rel(0x80B2_D240usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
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
/// - Address: `0x80A5FAD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a5fad0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5FAE0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_8016a5d0_80a5fae0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0 + 0x10) as usize;
        call1(method_2, (this + 0x5C0) as u32);
        let object_584 = read_u32(this + 0x584) as usize;
        let method = read_u32(object_584 + 0x10) as usize;
        call1(method, (this + 0x584) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544 + 0x10) as usize;
        call1(method_3, (this + 0x544) as u32);
    }
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5FB60` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_80056cf0_80a5fb60(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    let result = call2(0x8005_6CF0, field_4, 0x38);
    let chosen: u32;
    if result != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x100) as usize;
        let result_2 = call3(method, this as u32, arg4, arg5 as u32);
        chosen = result_2;
    } else {
        let result_3 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        if result_3 == 1 {
            let field_348 = u32::from(read_u8(this + 0x348));
            let result_4 = call2(platform::rel(0x80A5_FDF0usize), this as u32, field_348);
            return result_4;
        }
        if result_3 == 3 {
            let field_348_2 = u32::from(read_u8(this + 0x348));
            let result_5 = call2(platform::rel(0x80A5_FDF0usize), this as u32, field_348_2);
            return result_5;
        }
        if result_3 == 0 {
            let result_6 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
            return result_6;
        }
        chosen = result_3;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A5FEE0` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_800b8700_80a5fee0(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_D26Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_D270usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_D268usize));
    write_u32(stack + 0x34, 0);
    let global_4 = read_f32(platform::rel(0x80B2_D274usize));
    write_u32(stack + 0x38, 0);
    let global_5 = read_f32(platform::rel(0x80B2_D238usize));
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_u32(stack + 0x60, 0);
    write_u32(stack + 0x64, 0);
    write_u32(stack + 0x68, 0);
    write_u32(stack + 0x30, 0);
    let field_b4_2 = read_f32(this + 0xB4);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(stack + 0x24, field_ac);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_3)));
    write_f32(stack + 0x14, field_b4);
    write_f32(stack + 0x34, field_ac_2);
    write_f32(stack + 0x38, field_b0_2);
    write_f32(stack + 0x3C, field_b4_2);
    write_f32(stack + 0x18, global);
    write_f32(stack + 0x1C, global_2);
    write_f32(stack + 0x20, global_4);
    write_f32(stack + 0x40, global);
    write_f32(stack + 0x44, global_2);
    write_f32(stack + 0x48, global_4);
    write_f32(stack + 0x4C, global_5);
    write_f32(stack + 0x50, global_5);
    write_f32(stack + 0x54, global_5);
    write_f32(stack + 0x58, global_5);
    write_f32(stack + 0x5C, global_5);
    write_f32(stack + 0x60, global_5);
    write_f32(stack + 0x64, global_5);
    write_f32(stack + 0x68, global_5);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x30) as u32, 1, platform::rel(0x80B2_D228u32), global_4, global_2, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_3)), field_b4, field_b4_2, field_b0_2);
    call4(0x802D_CA98, (stack + 0x30) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A600A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a600a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60240` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60240() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A60330` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80a60330(this: usize) {
    let global = read_f32(platform::rel(0x80B2_D238usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u32(this + 0x5F0, 0x28);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60350` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60350() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60430` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60580` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60580() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A606D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a606d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60840` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60840() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A60850` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_d4_80a60850(this: usize) -> u32 {
    let field_5f0 = read_u32(this + 0x5F0);
    write_u32(this + 0x5F0, field_5f0.wrapping_sub(1));
    if (field_5f0.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_1CA0u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A60880` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_800e20a0_80a60880(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    let field_430 = u32::from(read_u8(this + 0x430));
    let field_428 = read_u32(this + 0x428);
    let global = read_f32(platform::rel(0x80B2_D238usize));
    let field_7f4d2d68 = read_f32(((field_430 << 2).wrapping_add(platform::rel(0x80B2_D298u32))) as usize);
    let global_2 = read_f32(platform::rel(0x80B2_D268usize));
    let global_3 = read_f32(platform::rel(0x80B2_D2A0usize));
    let global_4 = read_f32(platform::rel(0x80B2_D2A4usize));
    let field_431 = u32::from(read_u8(this + 0x431));
    write_u32(this + 0x274, 0);
    write_u8(this + 0x348, field_430 as u8);
    write_f32(this + 0xE8, field_7f4d2d68);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global);
    let chosen: u32;
    if field_428 != 0xFFFF_FFFF {
        let chosen_2: u32;
        if (field_431 as i8 as u32) <= 3 {
            let global_5 = read_f32(0x8042_CC88);
            let global_6 = read_u32(0x8042_A050);
            let global_7 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_2 = method_call(global_6, this as u32, field_428, field_431 as i8 as u32, global_5, global_7, global_2, field_7f4d2d68);
            chosen_2 = result_2;
        } else {
            chosen_2 = platform::rel(0x80B2_D298u32);
        }
        chosen = chosen_2;
    } else {
        chosen = platform::rel(0x80B2_D298u32);
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A60950` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a60950() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A60960` (`d_enemiesNP`), 64 bytes.
pub unsafe fn step_through_8006cde0_80a60960(this: usize) -> u32 {
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_sub(0x300) as u16);
    call2(0x8006_CDE0, this as u32, field_100);
    let result_2 = call1(0x8009_55F0, this as u32);
    result_2
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A60A70` (`d_enemiesNP`), 1604 bytes.
pub unsafe fn step_through_8015f7c0_80a60a70() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_8058usize));
    let global_2 = read_u32(platform::rel(0x80B4_805Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_8060usize));
    let global_4 = read_u32(platform::rel(0x80B4_8064usize));
    let global_5 = read_u32(platform::rel(0x80B4_8068usize));
    let global_6 = read_u32(platform::rel(0x80B4_806Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_8070usize));
    let global_8 = read_u32(platform::rel(0x80B4_8074usize));
    let global_9 = read_u32(platform::rel(0x80B4_8078usize));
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
    method_call(platform::rel(0x80B7_1CA0u32), platform::rel(0x80B4_8178u32), platform::rel(0x80B4_8070u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_1CA0usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1CACusize), local_11c);
    write_u32(platform::rel(0x80B7_1CB0usize), local_120);
    write_u32(platform::rel(0x80B7_1CB4usize), local_124);
    write_u32(platform::rel(0x80B7_1CB8usize), local_110);
    write_u32(platform::rel(0x80B7_1CBCusize), local_114);
    write_u32(platform::rel(0x80B7_1CC0usize), local_118);
    write_u32(platform::rel(0x80B7_1CC4usize), local_104);
    write_u32(platform::rel(0x80B7_1CC8usize), local_108);
    write_u32(platform::rel(0x80B7_1CCCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1CA0u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1C90u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B4_807Cusize));
    let global_11 = read_u32(platform::rel(0x80B4_8080usize));
    let global_12 = read_u32(platform::rel(0x80B4_8084usize));
    let global_13 = read_u32(platform::rel(0x80B4_8088usize));
    let global_14 = read_u32(platform::rel(0x80B4_808Cusize));
    let global_15 = read_u32(platform::rel(0x80B4_8090usize));
    let global_16 = read_u32(platform::rel(0x80B4_8094usize));
    let global_17 = read_u32(platform::rel(0x80B4_8098usize));
    let global_18 = read_u32(platform::rel(0x80B4_809Cusize));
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
    method_call(platform::rel(0x80B7_1CE0u32), platform::rel(0x80B4_819Cu32), platform::rel(0x80B4_8094u32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_1CE0usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1CECusize), local_f8);
    write_u32(platform::rel(0x80B7_1CF0usize), local_fc);
    write_u32(platform::rel(0x80B7_1CF4usize), local_100);
    write_u32(platform::rel(0x80B7_1CF8usize), local_ec);
    write_u32(platform::rel(0x80B7_1CFCusize), local_f0);
    write_u32(platform::rel(0x80B7_1D00usize), local_f4);
    write_u32(platform::rel(0x80B7_1D04usize), local_e0);
    write_u32(platform::rel(0x80B7_1D08usize), local_e4);
    write_u32(platform::rel(0x80B7_1D0Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1CE0u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1CD0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B4_80A0usize));
    let global_20 = read_u32(platform::rel(0x80B4_80A4usize));
    let global_21 = read_u32(platform::rel(0x80B4_80A8usize));
    let global_22 = read_u32(platform::rel(0x80B4_80ACusize));
    let global_23 = read_u32(platform::rel(0x80B4_80B0usize));
    let global_24 = read_u32(platform::rel(0x80B4_80B4usize));
    let global_25 = read_u32(platform::rel(0x80B4_80B8usize));
    let global_26 = read_u32(platform::rel(0x80B4_80BCusize));
    let global_27 = read_u32(platform::rel(0x80B4_80C0usize));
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
    method_call(platform::rel(0x80B7_1D20u32), platform::rel(0x80B4_81BCu32), platform::rel(0x80B4_80B8u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_1D20usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1D2Cusize), local_d4);
    write_u32(platform::rel(0x80B7_1D30usize), local_d8);
    write_u32(platform::rel(0x80B7_1D34usize), local_dc);
    write_u32(platform::rel(0x80B7_1D38usize), local_c8);
    write_u32(platform::rel(0x80B7_1D3Cusize), local_cc);
    write_u32(platform::rel(0x80B7_1D40usize), local_d0);
    write_u32(platform::rel(0x80B7_1D44usize), local_bc);
    write_u32(platform::rel(0x80B7_1D48usize), local_c0);
    write_u32(platform::rel(0x80B7_1D4Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1D20u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1D10u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B4_80C4usize));
    let global_29 = read_u32(platform::rel(0x80B4_80C8usize));
    let global_30 = read_u32(platform::rel(0x80B4_80CCusize));
    let global_31 = read_u32(platform::rel(0x80B4_80D0usize));
    let global_32 = read_u32(platform::rel(0x80B4_80D4usize));
    let global_33 = read_u32(platform::rel(0x80B4_80D8usize));
    let global_34 = read_u32(platform::rel(0x80B4_80DCusize));
    let global_35 = read_u32(platform::rel(0x80B4_80E0usize));
    let global_36 = read_u32(platform::rel(0x80B4_80E4usize));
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
    method_call(platform::rel(0x80B7_1D60u32), platform::rel(0x80B4_81D8u32), platform::rel(0x80B4_80DCu32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_1D60usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1D6Cusize), local_b0);
    write_u32(platform::rel(0x80B7_1D70usize), local_b4);
    write_u32(platform::rel(0x80B7_1D74usize), local_b8);
    write_u32(platform::rel(0x80B7_1D78usize), local_a4);
    write_u32(platform::rel(0x80B7_1D7Cusize), local_a8);
    write_u32(platform::rel(0x80B7_1D80usize), local_ac);
    write_u32(platform::rel(0x80B7_1D84usize), local_98);
    write_u32(platform::rel(0x80B7_1D88usize), local_9c);
    write_u32(platform::rel(0x80B7_1D8Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1D60u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1D50u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B4_80E8usize));
    let global_38 = read_u32(platform::rel(0x80B4_80ECusize));
    let global_39 = read_u32(platform::rel(0x80B4_80F0usize));
    let global_40 = read_u32(platform::rel(0x80B4_80F4usize));
    let global_41 = read_u32(platform::rel(0x80B4_80F8usize));
    let global_42 = read_u32(platform::rel(0x80B4_80FCusize));
    let global_43 = read_u32(platform::rel(0x80B4_8100usize));
    let global_44 = read_u32(platform::rel(0x80B4_8104usize));
    let global_45 = read_u32(platform::rel(0x80B4_8108usize));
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
    method_call(platform::rel(0x80B7_1DA0u32), platform::rel(0x80B4_81F8u32), platform::rel(0x80B4_8100u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_1DA0usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1DACusize), local_8c);
    write_u32(platform::rel(0x80B7_1DB0usize), local_90);
    write_u32(platform::rel(0x80B7_1DB4usize), local_94);
    write_u32(platform::rel(0x80B7_1DB8usize), local_80);
    write_u32(platform::rel(0x80B7_1DBCusize), local_84);
    write_u32(platform::rel(0x80B7_1DC0usize), local_88);
    write_u32(platform::rel(0x80B7_1DC4usize), local_74);
    write_u32(platform::rel(0x80B7_1DC8usize), local_78);
    write_u32(platform::rel(0x80B7_1DCCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1DA0u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1D90u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B4_810Cusize));
    let global_47 = read_u32(platform::rel(0x80B4_8110usize));
    let global_48 = read_u32(platform::rel(0x80B4_8114usize));
    let global_49 = read_u32(platform::rel(0x80B4_8118usize));
    let global_50 = read_u32(platform::rel(0x80B4_811Cusize));
    let global_51 = read_u32(platform::rel(0x80B4_8120usize));
    let global_52 = read_u32(platform::rel(0x80B4_8124usize));
    let global_53 = read_u32(platform::rel(0x80B4_8128usize));
    let global_54 = read_u32(platform::rel(0x80B4_812Cusize));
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
    method_call(platform::rel(0x80B7_1DE0u32), platform::rel(0x80B4_8218u32), platform::rel(0x80B4_8124u32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_1DE0usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1DECusize), local_68);
    write_u32(platform::rel(0x80B7_1DF0usize), local_6c);
    write_u32(platform::rel(0x80B7_1DF4usize), local_70);
    write_u32(platform::rel(0x80B7_1DF8usize), local_5c);
    write_u32(platform::rel(0x80B7_1DFCusize), local_60);
    write_u32(platform::rel(0x80B7_1E00usize), local_64);
    write_u32(platform::rel(0x80B7_1E04usize), local_50);
    write_u32(platform::rel(0x80B7_1E08usize), local_54);
    write_u32(platform::rel(0x80B7_1E0Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1DE0u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1DD0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B4_8130usize));
    let global_56 = read_u32(platform::rel(0x80B4_8134usize));
    let global_57 = read_u32(platform::rel(0x80B4_8138usize));
    let global_58 = read_u32(platform::rel(0x80B4_813Cusize));
    let global_59 = read_u32(platform::rel(0x80B4_8140usize));
    let global_60 = read_u32(platform::rel(0x80B4_8144usize));
    let global_61 = read_u32(platform::rel(0x80B4_8148usize));
    let global_62 = read_u32(platform::rel(0x80B4_814Cusize));
    let global_63 = read_u32(platform::rel(0x80B4_8150usize));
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
    method_call(platform::rel(0x80B7_1E20u32), platform::rel(0x80B4_8238u32), platform::rel(0x80B4_8148u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_1E20usize), platform::rel(0x80B4_82ACu32));
    write_u32(platform::rel(0x80B7_1E2Cusize), local_44);
    write_u32(platform::rel(0x80B7_1E30usize), local_48);
    write_u32(platform::rel(0x80B7_1E34usize), local_4c);
    write_u32(platform::rel(0x80B7_1E38usize), local_38);
    write_u32(platform::rel(0x80B7_1E3Cusize), local_3c);
    write_u32(platform::rel(0x80B7_1E40usize), local_40);
    write_u32(platform::rel(0x80B7_1E44usize), local_2c);
    write_u32(platform::rel(0x80B7_1E48usize), local_30);
    write_u32(platform::rel(0x80B7_1E4Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_1E20u32), platform::rel(0x80A6_10C0u32), platform::rel(0x80B7_1E10u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B4_8154usize));
    let global_65 = read_u32(platform::rel(0x80B4_8158usize));
    let global_66 = read_u32(platform::rel(0x80B4_815Cusize));
    let global_67 = read_u32(platform::rel(0x80B4_8160usize));
    let global_68 = read_u32(platform::rel(0x80B4_8164usize));
    let global_69 = read_u32(platform::rel(0x80B4_8168usize));
    let global_70 = read_u32(platform::rel(0x80B4_816Cusize));
    let global_71 = read_u32(platform::rel(0x80B4_8170usize));
    let global_72 = read_u32(platform::rel(0x80B4_8174usize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_1180usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B4_816Cu32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_1E5Cu32), platform::rel(0x80B4_8258u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_1E68usize), local_20);
    write_u32(platform::rel(0x80B7_1E6Cusize), local_24);
    write_u32(platform::rel(0x80B7_1E70usize), local_28);
    write_u32(platform::rel(0x80B7_1E74usize), local_14);
    write_u32(platform::rel(0x80B7_1E78usize), local_18);
    write_u32(platform::rel(0x80B7_1E7Cusize), local_1c);
    write_u32(platform::rel(0x80B7_1E80usize), local_8);
    write_u32(platform::rel(0x80B7_1E84usize), local_c);
    write_u32(platform::rel(0x80B7_1E88usize), local_10);
    write_u32(platform::rel(0x80B7_1E5Cusize), platform::rel(0x80B4_8278u32));
    write_u32(platform::rel(0x80B7_1E8Cusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_17 = method_call(platform::rel(0x80B7_1E5Cu32), platform::rel(0x80A6_1120u32), platform::rel(0x80B7_1E50u32), platform::rel(0x80B4_8278u32), local_c, local_8, local_1c, local_18);
    result_17
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A61190` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a61270_80a61190(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A6_1270usize), field_30);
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
/// - Address: `0x80A613E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a613e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A61820` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a61820() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A61920` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_80064f50_80a61920(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        let field_72d = u32::from(read_u8(this + 0x72D));
        if field_72d != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0x290) as usize;
            call1(method, this as u32);
        }
        call1(platform::rel(0x80A6_1C00usize), this as u32);
        call1(platform::rel(0x80A6_1D60usize), this as u32);
        let field_72f = u32::from(read_u8(this + 0x72F));
        if field_72f != 0 {
            let object_5bc = read_u32(this + 0x5BC) as usize;
            let method_3 = read_u32(object_5bc + 0xA0) as usize;
            call6(method_3, (this + 0x5BC) as u32, platform::rel(0x80B4_8C30u32), 0, (this + 0x710) as u32, 0, 0);
        }
        let field_730 = u32::from(read_u8(this + 0x730));
        if field_730 != 0 {
            call1(platform::rel(0x80A6_1E10usize), this as u32);
        }
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A61A00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a61a00() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A61A10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a61a10(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A61A70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a61a70() {
}

/// Calls `0x80A61C00`.
///
/// # Original (untabled)
/// - Address: `0x80A62030` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a61c00_80a62030(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A6_1C00usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62040` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62040() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A62050` (`d_enemiesNP`), 380 bytes.
pub unsafe fn step_through_80064a30_80a62050(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method_2, object_4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global = read_f32(platform::rel(0x80B2_D410usize));
    write_f32(stack, field_90);
    write_f32(stack + 4, field_94);
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 8) as u32, field_94, field_90);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x3E8) as usize;
    let result_4 = call1(method, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result_4 as i8 as u32, 0);
    let result_6 = call1(0x8009_F630, object_4 as u32);
    let global_2 = read_u32(platform::rel(0x80B2_D400usize));
    let global_3 = read_u32(platform::rel(0x80B2_D408usize));
    let global_4 = read_u32(platform::rel(0x80B2_D3F4usize));
    let global_5 = read_u32(platform::rel(0x80B2_D3F8usize));
    let global_6 = read_u32(platform::rel(0x80B2_D3FCusize));
    let global_7 = read_u32(platform::rel(0x80B2_D40Cusize));
    write_u32(stack + 0x34, global_7);
    let global_8 = read_u32(platform::rel(0x80B2_D3F0usize));
    let field_7f4d2ce8 = read_f32(((((result & 0xFF).rotate_left(2)) & 0x3FC).wrapping_add(platform::rel(0x80B2_D318u32))) as usize);
    let global_9 = read_f32(0x8042_C1BC);
    let global_10 = read_f32(0x8042_C1C0);
    let global_11 = read_f32(0x8042_C1B8);
    write_u32(stack + 0x18, global_8);
    write_u32(stack + 0x1C, global_4);
    write_u32(stack + 0x20, global_5);
    write_u32(stack + 0x24, global_6);
    write_u32(this + 0x428, result_6);
    write_u32(stack + 0x2C, result_6);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, field_7f4d2ce8);
    write_f32(this + 0x418, global_9);
    write_f32(this + 0x41C, global_10);
    write_f32(this + 0x420, global_11);
    write_u32(this + 0x424, global_2);
    write_u32(stack + 0x28, global_2);
    write_u32(this + 0x42C, global_3);
    write_u8(this + 0x430, (result & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u32(stack + 0x30, global_3);
    write_f32(stack + 0x18, field_7f4d2ce8);
    write_f32(stack + 0x1C, global_9);
    write_f32(stack + 0x20, global_10);
    write_f32(stack + 0x24, global_11);
    write_u8(stack + 0x34, (result & 0xFF) as u8);
    write_u8(stack + 0x35, field_0 as u8);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A621D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a621d0() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A621E0` (`d_enemiesNP`), 404 bytes.
pub unsafe fn step_through_8006ced0_80a621e0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let global = read_f32(platform::rel(0x80B2_D3D8usize));
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x6C) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
    let result = method_call(object_4 as u32, object_4 as u32, field_e8);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let field_0 = u32::from(read_u8(result as usize));
    let method = read_u32(object_60_2 + 0x15C) as usize;
    call1(method, this as u32);
    call2(0x8006_CED0, stack as u32, this as u32);
    let local_c = read_f32(stack + 4);
    let global_2 = read_f32(platform::rel(0x80B2_D438usize));
    let global_3 = read_u32(0x8042_9D40);
    write_f32(stack + 4, fadds(f64::from(local_c), f64::from(global_2)));
    let method_call = platform::guest_fn!(0x8006_6630, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call(global_3, stack as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0, local_c);
    let global_4 = read_u32(platform::rel(0x80B2_D418usize));
    let global_5 = read_u32(platform::rel(0x80B2_D41Cusize));
    let global_6 = read_u32(platform::rel(0x80B2_D420usize));
    let global_7 = read_u32(platform::rel(0x80B2_D424usize));
    let global_8 = read_u32(platform::rel(0x80B2_D428usize));
    let global_9 = read_u32(platform::rel(0x80B2_D42Cusize));
    let global_10 = read_u32(platform::rel(0x80B2_D430usize));
    let global_11 = read_u32(platform::rel(0x80B2_D434usize));
    write_u32(stack + 0x10, global_4);
    let field_7f4d2ce8 = read_f32((((((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF).rotate_left(2)) & 0x3FC).wrapping_add(platform::rel(0x80B2_D318u32))) as usize);
    write_u32(stack + 0x14, global_5);
    let global_12 = read_f32(0x8042_C1BC);
    write_u32(stack + 0x18, global_6);
    let global_13 = read_f32(0x8042_C1C0);
    write_u32(stack + 0x1C, global_7);
    let global_14 = read_f32(0x8042_C1B8);
    write_u32(stack + 0x20, global_8);
    write_u32(stack + 0x24, global_9);
    write_u32(stack + 0x28, global_10);
    write_u32(stack + 0x2C, global_11);
    write_f32(stack + 0x10, field_7f4d2ce8);
    write_f32(stack + 0x14, global_12);
    write_f32(stack + 0x18, global_13);
    write_f32(stack + 0x1C, global_14);
    let method_call = platform::guest_fn!(0x8009_F6D0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call((this + 0x510) as u32, 0x8043_0000, 0x8043_0000, 0x8043_0000, platform::rel(0x80B2_D318u32), global_11, global_10, global_9, global_13, global_12, field_7f4d2ce8);
    let local_1c = read_f32(stack + 0x14);
    let local_18 = read_f32(stack + 0x10);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_30 = read_u32(stack + 0x28);
    write_u32(this + 0x428, result_5);
    write_u32(stack + 0x24, result_5);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_18);
    write_f32(this + 0x418, local_1c);
    write_f32(this + 0x41C, local_20);
    write_f32(this + 0x420, local_24);
    write_u32(this + 0x424, local_28);
    write_u32(this + 0x42C, local_30);
    write_u8(this + 0x430, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u8(stack + 0x2C, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(stack + 0x2D, field_0 as u8);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A62380` (`d_enemiesNP`), 532 bytes.
pub unsafe fn step_through_800b8700_80a62380(this: usize) -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let field_735 = u32::from(read_u8(this + 0x735));
    let chosen: u32;
    if field_735 == 7 {
        let field_72e = u32::from(read_u8(this + 0x72E));
        if field_72e == 0 {
            let global = read_f32(platform::rel(0x80B2_D444usize));
            let field_b4 = read_f32(this + 0xB4);
            let field_ac = read_f32(this + 0xAC);
            let field_b0 = read_f32(this + 0xB0);
            let field_7f4d2cdc = read_f32(((field_735 << 3).wrapping_add(platform::rel(0x80B2_D324u32))) as usize);
            write_u32(stack + 0x34, 0);
            let field_7f4d2ce0 = read_f32(((field_735 << 3).wrapping_add(platform::rel(0x80B2_D320u32))) as usize);
            write_u32(stack + 0x38, 0);
            let global_2 = read_f32(platform::rel(0x80B2_D3D8usize));
            write_u32(stack + 0x3C, 0);
            write_u32(stack + 0x40, 0);
            write_u32(stack + 0x44, 0);
            write_u32(stack + 0x48, 0);
            write_u32(stack + 0x4C, 0);
            write_u32(stack + 0x50, 0);
            write_u32(stack + 0x54, 0);
            write_u32(stack + 0x58, 0);
            write_u32(stack + 0x5C, 0);
            write_u32(stack + 0x60, 0);
            write_u32(stack + 0x64, 0);
            write_u32(stack + 0x68, 0);
            write_f32(stack + 0x18, field_ac);
            write_f32(stack + 0x1C, fadds(f64::from(field_b0), f64::from(field_7f4d2cdc)));
            write_f32(stack + 0x20, field_b4);
            write_u32(stack + 0x30, 0);
            write_f32(stack + 0x34, field_ac);
            write_f32(stack + 0x38, fadds(f64::from(field_b0), f64::from(field_7f4d2cdc)));
            write_f32(stack + 0x3C, field_b4);
            write_f32(stack, global);
            write_f32(stack + 4, field_7f4d2ce0);
            write_f32(stack + 8, global);
            write_f32(stack + 0x40, global);
            write_f32(stack + 0x44, field_7f4d2ce0);
            write_f32(stack + 0x48, global);
            write_f32(stack + 0x4C, global_2);
            write_f32(stack + 0x50, global_2);
            write_f32(stack + 0x54, global_2);
            write_f32(stack + 0x58, global_2);
            write_f32(stack + 0x5C, global_2);
            write_f32(stack + 0x60, global_2);
            write_f32(stack + 0x64, global_2);
            write_f32(stack + 0x68, global_2);
            let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            let result = method_call((this + 0x484) as u32, (stack + 0x30) as u32, 1, platform::rel(0x80B2_D2B0u32), (field_735 << 3).wrapping_add(platform::rel(0x80B2_D320u32)), global, fadds(f64::from(field_b0), f64::from(field_7f4d2cdc)), field_ac, field_b4, field_7f4d2ce0);
            call4(0x802D_CA98, (stack + 0x30) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
            return result;
        }
        let field_b4_2 = read_f32(this + 0xB4);
        let field_ac_2 = read_f32(this + 0xAC);
        let field_b0_2 = read_f32(this + 0xB0);
        let global_3 = read_f32(platform::rel(0x80B2_D440usize));
        let global_4 = read_f32(platform::rel(0x80B2_D43Cusize));
        write_u32(stack + 0x70, 0);
        let global_5 = read_f32(platform::rel(0x80B2_D3E8usize));
        write_u32(stack + 0x74, 0);
        let global_6 = read_f32(platform::rel(0x80B2_D3D8usize));
        write_u32(stack + 0x78, 0);
        write_u32(stack + 0x7C, 0);
        write_u32(stack + 0x80, 0);
        write_u32(stack + 0x84, 0);
        write_u32(stack + 0x88, 0);
        write_u32(stack + 0x8C, 0);
        write_u32(stack + 0x90, 0);
        write_u32(stack + 0x94, 0);
        write_u32(stack + 0x98, 0);
        write_u32(stack + 0x9C, 0);
        write_u32(stack + 0xA0, 0);
        write_u32(stack + 0xA4, 0);
        write_f32(stack + 0x24, field_ac_2);
        write_f32(stack + 0x28, fsubs(f64::from(field_b0_2), f64::from(global_4)));
        write_f32(stack + 0x2C, field_b4_2);
        write_u32(stack + 0x6C, 0);
        write_f32(stack + 0x70, field_ac_2);
        write_f32(stack + 0x74, fsubs(f64::from(field_b0_2), f64::from(global_4)));
        write_f32(stack + 0x78, field_b4_2);
        write_f32(stack + 0xC, global_3);
        write_f32(stack + 0x10, global_5);
        write_f32(stack + 0x14, global_3);
        write_f32(stack + 0x7C, global_3);
        write_f32(stack + 0x80, global_5);
        write_f32(stack + 0x84, global_3);
        write_f32(stack + 0x88, global_6);
        write_f32(stack + 0x8C, global_6);
        write_f32(stack + 0x90, global_6);
        write_f32(stack + 0x94, global_6);
        write_f32(stack + 0x98, global_6);
        write_f32(stack + 0x9C, global_6);
        write_f32(stack + 0xA0, global_6);
        write_f32(stack + 0xA4, global_6);
        let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        let result_3 = method_call((this + 0x484) as u32, (stack + 0x6C) as u32, 1, platform::rel(0x80B2_D2B0u32), global_5, global_3, field_ac_2, fsubs(f64::from(field_b0_2), f64::from(global_4)), field_b4_2);
        call4(0x802D_CA98, (stack + 0x6C) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
        chosen = result_3;
    } else {
        let global_7 = read_f32(platform::rel(0x80B2_D444usize));
        let field_b4_3 = read_f32(this + 0xB4);
        let field_ac_3 = read_f32(this + 0xAC);
        let field_b0_3 = read_f32(this + 0xB0);
        let field_7f4d2cdc_2 = read_f32(((field_735 << 3).wrapping_add(platform::rel(0x80B2_D324u32))) as usize);
        write_u32(stack + 0x34, 0);
        let field_7f4d2ce0_2 = read_f32(((field_735 << 3).wrapping_add(platform::rel(0x80B2_D320u32))) as usize);
        write_u32(stack + 0x38, 0);
        let global_8 = read_f32(platform::rel(0x80B2_D3D8usize));
        write_u32(stack + 0x3C, 0);
        write_u32(stack + 0x40, 0);
        write_u32(stack + 0x44, 0);
        write_u32(stack + 0x48, 0);
        write_u32(stack + 0x4C, 0);
        write_u32(stack + 0x50, 0);
        write_u32(stack + 0x54, 0);
        write_u32(stack + 0x58, 0);
        write_u32(stack + 0x5C, 0);
        write_u32(stack + 0x60, 0);
        write_u32(stack + 0x64, 0);
        write_u32(stack + 0x68, 0);
        write_f32(stack + 0x18, field_ac_3);
        write_f32(stack + 0x1C, fadds(f64::from(field_b0_3), f64::from(field_7f4d2cdc_2)));
        write_f32(stack + 0x20, field_b4_3);
        write_u32(stack + 0x30, 0);
        write_f32(stack + 0x34, field_ac_3);
        write_f32(stack + 0x38, fadds(f64::from(field_b0_3), f64::from(field_7f4d2cdc_2)));
        write_f32(stack + 0x3C, field_b4_3);
        write_f32(stack, global_7);
        write_f32(stack + 4, field_7f4d2ce0_2);
        write_f32(stack + 8, global_7);
        write_f32(stack + 0x40, global_7);
        write_f32(stack + 0x44, field_7f4d2ce0_2);
        write_f32(stack + 0x48, global_7);
        write_f32(stack + 0x4C, global_8);
        write_f32(stack + 0x50, global_8);
        write_f32(stack + 0x54, global_8);
        write_f32(stack + 0x58, global_8);
        write_f32(stack + 0x5C, global_8);
        write_f32(stack + 0x60, global_8);
        write_f32(stack + 0x64, global_8);
        write_f32(stack + 0x68, global_8);
        let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        let result_5 = method_call((this + 0x484) as u32, (stack + 0x30) as u32, 1, platform::rel(0x80B2_D2B0u32), (field_735 << 3).wrapping_add(platform::rel(0x80B2_D320u32)), global_7, fadds(f64::from(field_b0_3), f64::from(field_7f4d2cdc_2)), field_ac_3, field_b4_3, field_7f4d2ce0_2);
        call4(0x802D_CA98, (stack + 0x30) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
        chosen = result_5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A625A0` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_800a16a0_80a625a0(this: usize) -> u32 {
    call1(0x800A_16A0, this as u32);
    let global = read_f32(platform::rel(0x80B2_D3D8usize));
    let global_2 = read_f32(0x8042_C1B8);
    let global_3 = read_f32(0x8042_C1BC);
    let global_4 = read_f32(0x8042_C1C0);
    let field_414 = read_f32(this + 0x414);
    write_f32(this + 0x114, global_2);
    let global_5 = read_f32(platform::rel(0x80B2_D384usize));
    write_f32(this + 0xE8, field_414);
    let global_6 = read_f32(platform::rel(0x80B2_D380usize));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x104, 0);
    write_u8(this + 0x45D, 1);
    write_u8(this + 0x730, 0);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_1A80usize), fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, 1, 0, 0, global_5, global_6, global, global_3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x29C) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2B0) as usize;
    let result_4 = call1(method_2, this as u32);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62670` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62670() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62680` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62680() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A62690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a62690(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A626A0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_8015f200_80a626a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    if field_459 == 1 {
        chosen = 0x7FFF;
    } else {
        chosen = 0xFFFF_8001;
    }
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack, field_104 as u16);
    call5(0x8015_F200, stack as u32, chosen, 8, 0x200, 8);
    let local_8 = read_u16(stack) as i16 as u32;
    write_u16(this + 0x104, local_8 as u16);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_459_2 = u32::from(read_u8(this + 0x459));
    let chosen_2: u32;
    if field_459_2 == 0 {
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        write_u16(this + 0x102, field_102.wrapping_add(0x7D0) as u16);
        chosen_2 = field_102;
    } else {
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        write_u16(this + 0x102, field_102_2.wrapping_sub(0x7D0) as u16);
        chosen_2 = field_102_2;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A627D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a627d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A627E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a627e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A628E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a628e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62C00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62c00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62E10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62e10() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A62F40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a62f40() -> u32 {
    0
}

/// Calls the virtual method in slot `+0x2AC`.
///
/// # Original (untabled)
/// - Address: `0x80A62F50` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_2ac_80a62f50(this: usize) -> u32 {
    write_u8(this + 0x5B8, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2AC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A62F70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a62f70() {
}

/// Calls the virtual method in slot `+0x2AC`.
///
/// # Original (untabled)
/// - Address: `0x80A63090` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_2ac_80a63090(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_D3D8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u8(this + 0x5B8, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2AC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A630C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a630c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63260` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63260() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63370` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63370() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63380() {
}

/// Calls `0x80A61B20`.
///
/// # Original (untabled)
/// - Address: `0x80A63390` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a61b20_80a63390(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A6_1B20usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63470` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63470() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63560` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_slot_2b0_80a63560(this: usize) -> u32 {
    let field_731 = u32::from(read_u8(this + 0x731));
    let global = read_f32(platform::rel(0x80B2_D470usize));
    let field_7f4d2c30 = read_u16(((field_731.wrapping_sub(1) << 1).wrapping_add(platform::rel(0x80B2_D3D0u32))) as usize) as i16 as u32;
    write_u16(this + 0x728, field_7f4d2c30 as u16);
    write_u16(this + 0x104, field_7f4d2c30 as u16);
    write_f32(this + 0xB4, global);
    write_u8(this + 0x734, 3);
    write_u16(this + 0x72A, 0);
    write_u32(this + 0x360, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call5(method, this as u32, 0, 3, field_7f4d2c30, field_731);
    result
}

/// Calls the virtual method in slot `+0x298`.
///
/// # Original (untabled)
/// - Address: `0x80A635C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_298_80a635c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x298) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A637C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a637c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A637D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a637d0() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A638D0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a638d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A638E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a638e0() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63A10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a63a10(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63a20() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63B50` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a63b50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63B60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63b60() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63BF0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a63bf0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63C00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63c00() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63CC0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a63cc0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63CD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63cd0() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63D90` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_slot_2b0_80a63d90(this: usize) -> u32 {
    let field_728 = read_u16(this + 0x728) as i16 as u32;
    let field_71c = read_f32(this + 0x71C);
    write_u16(this + 0x104, field_728 as u16);
    write_f32(this + 0xAC, field_71c);
    write_u8(this + 0x733, 8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call2(method, this as u32, field_728);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63DC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63dc0() {
}

/// Calls the virtual method in slot `+0x2B0`.
///
/// # Original (untabled)
/// - Address: `0x80A63E40` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2b0_80a63e40(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A63E50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a63e50() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A63F90` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a63f90(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x214, stack as u32, 0);
    result_2
}

/// Writes fixed values, starting at `+0x72F`.
///
/// # Original (untabled)
/// - Address: `0x80A63FE0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_72f_80a63fe0(this: usize) {
    write_u8(this + 0x72F, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A641E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a641e0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65420` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a65500_80a65420(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A6_5500usize), field_30);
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
/// - Address: `0x80A65670` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a65670(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A657A0` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_80a65850_80a657a0(this: usize) -> u32 {
    call1(platform::rel(0x80A6_5850usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_D4C8usize));
    let global_2 = read_f32(platform::rel(0x80B2_D4D0usize));
    let global_3 = read_f32(platform::rel(0x80B2_D4CCusize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    write_u8(this + 0x36D, 0);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D490u32), global_3, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x5C0, (field_4 & 7) as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_2410u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65940` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80064f50_80a65940(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_5bc = u32::from(read_u8(this + 0x5BC));
    if field_5bc == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65B30` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_800a0dc0_80a65b30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x15C) as usize;
    call1(method, this as u32);
    call2(0x800A_0DC0, this as u32, 0);
    1
}

/// Calls `0x800A0DC0`.
///
/// # Original (untabled)
/// - Address: `0x80A65B80` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800a0dc0_80a65b80(arg3: u32) -> u32 {
    call2(0x800A_0DC0, arg3, 0);
    1
}

/// Calls `0x800A0DC0`.
///
/// # Original (untabled)
/// - Address: `0x80A65BB0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800a0dc0_80a65bb0(arg3: u32) -> u32 {
    call2(0x800A_0DC0, arg3, 0);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65BE0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_8006ced0_80a65be0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_D4C8usize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, u32, f32) -> u32);
    method_call(stack as u32, this as u32, object_4 as u32, field_e8);
    let global_2 = read_u32(0x8042_9D40);
    call5(0x8006_6630, global_2, stack as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x15C) as usize;
    call1(method, this as u32);
    call2(0x800A_0DC0, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65C90` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_80097ea0_80a65c90(this: usize) -> u32 {
    call1(0x8009_7EA0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x224) as usize;
    call1(method, this as u32);
    1
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80A65DC0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_800a16a0_80a65dc0(this: usize) -> u32 {
    write_u8(this + 0x5BC, 0);
    let result = call1(0x800A_16A0, this as u32);
    result
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A65DD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a65dd0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Calls `0x800A1830`.
///
/// # Original (untabled)
/// - Address: `0x80A65DE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1830_80a65de0(arg3: u32) -> u32 {
    let result = call1(0x800A_1830, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A65DF0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8006ced0_80a65df0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, stack as u32, this as u32);
    call5(0x8016_C890, platform::rel(0x80B4_8C84u32), 0, stack as u32, 0, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result_3 = call1(method, this as u32);
    write_u8(this + 0x5BC, 0);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A65E60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a65e60() {
}

/// Calls `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80A65E70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80064d10_80a65e70(arg3: u32) -> u32 {
    let result = call2(0x8006_4D10, arg3, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A65F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a65f00() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80A65F10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80a65f10(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Stores 6 fields, starting at `+0x5BC`.
///
/// # Original (untabled)
/// - Address: `0x80A65F20` (`d_enemiesNP`), 88 bytes.
pub unsafe fn copy_into_5bc_80a65f20(this: usize) -> f32 {
    let field_5c0 = u32::from(read_u8(this + 0x5C0));
    let field_7f4d2b00 = read_f32(((field_5c0 << 2).wrapping_add(platform::rel(0x80B2_D500u32))) as usize);
    let field_7f4d2b10 = read_f32(((field_5c0 << 2).wrapping_add(platform::rel(0x80B2_D4F0u32))) as usize);
    let field_7f4d2af0 = read_u32(((field_5c0 << 2).wrapping_add(platform::rel(0x80B2_D510u32))) as usize);
    let field_7f4d2ae0 = read_u32(((field_5c0 << 2).wrapping_add(platform::rel(0x80B2_D520u32))) as usize);
    write_u8(this + 0x5BC, 0);
    write_u8(this + 0x5BD, 1);
    write_f32(this + 0xE8, field_7f4d2b10);
    write_f32(this + 0xEC, -field_7f4d2b00);
    write_u8(this + 0x5BE, field_7f4d2af0 as u8);
    write_u8(this + 0x5BF, field_7f4d2ae0 as u8);
    field_7f4d2b10
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A65F80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a65f80() {
}

/// Calls the virtual method in slot `+0x98`.
///
/// # Original (untabled)
/// - Address: `0x80A660C0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_98_80a660c0(this: usize) -> u32 {
    write_u8(this + 0x5BD, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x9C`.
///
/// # Original (untabled)
/// - Address: `0x80A660E0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_9c_80a660e0(this: usize) -> u32 {
    write_u8(this + 0x5BD, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x9C) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80A66100` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80a66100(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A661A0` (`d_enemiesNP`), 1056 bytes.
pub unsafe fn step_through_8015f7c0_80a661a0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_8F30usize));
    let global_2 = read_u32(platform::rel(0x80B4_8F34usize));
    let global_3 = read_u32(platform::rel(0x80B4_8F38usize));
    let global_4 = read_u32(platform::rel(0x80B4_8F3Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_8F40usize));
    let global_6 = read_u32(platform::rel(0x80B4_8F44usize));
    let global_7 = read_u32(platform::rel(0x80B4_8F48usize));
    let global_8 = read_u32(platform::rel(0x80B4_8F4Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_8F50usize));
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
    method_call(platform::rel(0x80B7_2410u32), platform::rel(0x80B4_8FE4u32), platform::rel(0x80B4_8F48u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_2410usize), platform::rel(0x80B4_90C8u32));
    write_u32(platform::rel(0x80B7_241Cusize), local_b0);
    write_u32(platform::rel(0x80B7_2420usize), local_b4);
    write_u32(platform::rel(0x80B7_2424usize), local_b8);
    write_u32(platform::rel(0x80B7_2428usize), local_a4);
    write_u32(platform::rel(0x80B7_242Cusize), local_a8);
    write_u32(platform::rel(0x80B7_2430usize), local_ac);
    write_u32(platform::rel(0x80B7_2434usize), local_98);
    write_u32(platform::rel(0x80B7_2438usize), local_9c);
    write_u32(platform::rel(0x80B7_243Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2410u32), platform::rel(0x80A6_65C0u32), platform::rel(0x80B7_2400u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80B4_8F54usize));
    let global_11 = read_u32(platform::rel(0x80B4_8F58usize));
    let global_12 = read_u32(platform::rel(0x80B4_8F5Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_8F60usize));
    let global_14 = read_u32(platform::rel(0x80B4_8F64usize));
    let global_15 = read_u32(platform::rel(0x80B4_8F68usize));
    let global_16 = read_u32(platform::rel(0x80B4_8F6Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_8F70usize));
    let global_18 = read_u32(platform::rel(0x80B4_8F74usize));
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
    method_call(platform::rel(0x80B7_2450u32), platform::rel(0x80B4_9008u32), platform::rel(0x80B4_8F6Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_2450usize), platform::rel(0x80B4_90C8u32));
    write_u32(platform::rel(0x80B7_245Cusize), local_8c);
    write_u32(platform::rel(0x80B7_2460usize), local_90);
    write_u32(platform::rel(0x80B7_2464usize), local_94);
    write_u32(platform::rel(0x80B7_2468usize), local_80);
    write_u32(platform::rel(0x80B7_246Cusize), local_84);
    write_u32(platform::rel(0x80B7_2470usize), local_88);
    write_u32(platform::rel(0x80B7_2474usize), local_74);
    write_u32(platform::rel(0x80B7_2478usize), local_78);
    write_u32(platform::rel(0x80B7_247Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2450u32), platform::rel(0x80A6_65C0u32), platform::rel(0x80B7_2440u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80B4_8F78usize));
    let global_20 = read_u32(platform::rel(0x80B4_8F7Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_8F80usize));
    let global_22 = read_u32(platform::rel(0x80B4_8F84usize));
    let global_23 = read_u32(platform::rel(0x80B4_8F88usize));
    let global_24 = read_u32(platform::rel(0x80B4_8F8Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_8F90usize));
    let global_26 = read_u32(platform::rel(0x80B4_8F94usize));
    let global_27 = read_u32(platform::rel(0x80B4_8F98usize));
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
    method_call(platform::rel(0x80B7_2490u32), platform::rel(0x80B4_9028u32), platform::rel(0x80B4_8F90u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_2490usize), platform::rel(0x80B4_90C8u32));
    write_u32(platform::rel(0x80B7_249Cusize), local_68);
    write_u32(platform::rel(0x80B7_24A0usize), local_6c);
    write_u32(platform::rel(0x80B7_24A4usize), local_70);
    write_u32(platform::rel(0x80B7_24A8usize), local_5c);
    write_u32(platform::rel(0x80B7_24ACusize), local_60);
    write_u32(platform::rel(0x80B7_24B0usize), local_64);
    write_u32(platform::rel(0x80B7_24B4usize), local_50);
    write_u32(platform::rel(0x80B7_24B8usize), local_54);
    write_u32(platform::rel(0x80B7_24BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2490u32), platform::rel(0x80A6_65C0u32), platform::rel(0x80B7_2480u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80B4_8F9Cusize));
    let global_29 = read_u32(platform::rel(0x80B4_8FA0usize));
    let global_30 = read_u32(platform::rel(0x80B4_8FA4usize));
    let global_31 = read_u32(platform::rel(0x80B4_8FA8usize));
    let global_32 = read_u32(platform::rel(0x80B4_8FACusize));
    let global_33 = read_u32(platform::rel(0x80B4_8FB0usize));
    let global_34 = read_u32(platform::rel(0x80B4_8FB4usize));
    let global_35 = read_u32(platform::rel(0x80B4_8FB8usize));
    let global_36 = read_u32(platform::rel(0x80B4_8FBCusize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_6690usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B4_8FB4u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B7_24CCu32), platform::rel(0x80B4_904Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_24D8usize), local_44);
    write_u32(platform::rel(0x80B7_24DCusize), local_48);
    write_u32(platform::rel(0x80B7_24E0usize), local_4c);
    write_u32(platform::rel(0x80B7_24E4usize), local_38);
    write_u32(platform::rel(0x80B7_24E8usize), local_3c);
    write_u32(platform::rel(0x80B7_24ECusize), local_40);
    write_u32(platform::rel(0x80B7_24F0usize), local_2c);
    write_u32(platform::rel(0x80B7_24F4usize), local_30);
    write_u32(platform::rel(0x80B7_24F8usize), local_34);
    write_u32(platform::rel(0x80B7_24CCusize), platform::rel(0x80B4_9094u32));
    write_u32(platform::rel(0x80B7_24FCusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_24CCu32), platform::rel(0x80A6_6620u32), platform::rel(0x80B7_24C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80B4_8FC0usize));
    let global_38 = read_u32(platform::rel(0x80B4_8FC4usize));
    let global_39 = read_u32(platform::rel(0x80B4_8FC8usize));
    let global_40 = read_u32(platform::rel(0x80B4_8FCCusize));
    let global_41 = read_u32(platform::rel(0x80B4_8FD0usize));
    let global_42 = read_u32(platform::rel(0x80B4_8FD4usize));
    let global_43 = read_u32(platform::rel(0x80B4_8FD8usize));
    let global_44 = read_u32(platform::rel(0x80B4_8FDCusize));
    let global_45 = read_u32(platform::rel(0x80B4_8FE0usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_6680usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B4_8FD8u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_250Cu32), platform::rel(0x80B4_9070u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_2518usize), local_20);
    write_u32(platform::rel(0x80B7_251Cusize), local_24);
    write_u32(platform::rel(0x80B7_2520usize), local_28);
    write_u32(platform::rel(0x80B7_2524usize), local_14);
    write_u32(platform::rel(0x80B7_2528usize), local_18);
    write_u32(platform::rel(0x80B7_252Cusize), local_1c);
    write_u32(platform::rel(0x80B7_2530usize), local_8);
    write_u32(platform::rel(0x80B7_2534usize), local_c);
    write_u32(platform::rel(0x80B7_2538usize), local_10);
    write_u32(platform::rel(0x80B7_250Cusize), platform::rel(0x80B4_9094u32));
    write_u32(platform::rel(0x80B7_253Cusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_250Cu32), platform::rel(0x80A6_6620u32), platform::rel(0x80B7_2500u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A666A0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a66780_80a666a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A6_6780usize), field_30);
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
/// - Address: `0x80A668F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a668f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80A669D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_2_80a669d0() -> u32 {
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A669E0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80a669e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A66A40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn create_80a66a40() -> u32 {
    let result = call1(0x8016_28C0, 0xAB0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x80A6_6A70usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A66C80` (`d_enemiesNP`), 88 bytes.
pub unsafe fn destroy_80a66c80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_7EC0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A66CE0` (`d_enemiesNP`), 744 bytes.
pub unsafe fn step_through_80064b50_80a66ce0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0xAA4, field_4 >> 28);
    write_u32(this + 0xAA0, field_4 & 0xF);
    let result = call2(0x8006_4B50, this as u32, field_4 >> 28);
    let chosen: u32;
    if result == 0 {
        chosen = 2;
    } else {
        let field_ac = read_f32(this + 0xAC);
        let global = read_f32(platform::rel(0x80B2_D5B8usize));
        let pointer = read_u32(0x8042_9D40) as usize;
        write_f32(pointer + 0x44, fsubs(f64::from(field_ac), f64::from(global)));
        let method_call = platform::guest_fn!(platform::rel(0x80A6_73D0usize), fn(u32, u32, f32) -> u32);
        method_call(this as u32, pointer as u32, field_ac);
        let field_ac_2 = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x80B2_D5B8usize));
        let field_b0 = read_f32(this + 0xB0);
        let global_3 = read_f32(platform::rel(0x80B2_D5BCusize));
        let global_4 = read_f32(platform::rel(0x80B2_D5C0usize));
        let global_5 = read_f32(platform::rel(0x80B2_D5C4usize));
        write_f32(this + 0x7C0, field_ac_2);
        let global_6 = read_f32(platform::rel(0x80B2_D5C8usize));
        write_f32(this + 0x7C4, fadds(f64::from(global_3), f64::from(field_b0)));
        let global_7 = read_f32(platform::rel(0x80B2_D5CCusize));
        write_f32(this + 0x7C8, global_4);
        write_f32(this + 0xA84, fsubs(f64::from(field_ac_2), f64::from(global_2)));
        let global_8 = read_f32(platform::rel(0x80B4_93A8usize));
        let global_9 = read_f32(platform::rel(0x80B4_93ACusize));
        write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global_2)));
        write_f32(this + 0xA80, field_b0);
        write_f32(this + 0xA8C, global_7);
        write_u16(this + 0xA38, 0);
        write_f32(this + 0xA88, fsubs(f64::from(fadds(f64::from(global_9), f64::from(fadds(f64::from(fadds(f64::from(global_5), f64::from(field_b0))), f64::from(global_8))))), f64::from(global_6)));
        write_u8(this + 0xA44, 0xFF);
        write_f32(this + 0xA3C, global_7);
        write_u8(this + 0xA45, 0);
        write_u32(this + 0xA40, 0);
        write_u16(this + 0xA48, 0);
        write_u8(this + 0xA54, 0xFF);
        write_f32(this + 0xA4C, global_7);
        write_u8(this + 0xA55, 0);
        write_u32(this + 0xA50, 0);
        write_u16(this + 0xA58, 0);
        write_u8(this + 0xA64, 0xFF);
        write_f32(this + 0xA5C, global_7);
        write_u8(this + 0xA65, 0);
        write_u32(this + 0xA60, 0);
        write_u16(this + 0xA68, 0);
        write_u8(this + 0xA74, 0xFF);
        write_f32(this + 0xA6C, global_7);
        write_u8(this + 0xA75, 0);
        write_u32(this + 0xA70, 0);
        write_u32(this + 0xA9C, 0);
        write_u8(this + 0xAAA, 0);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D544u32), 0, global_7, global_6, fadds(f64::from(global_9), f64::from(fadds(f64::from(fadds(f64::from(global_5), f64::from(field_b0))), f64::from(global_8)))), fadds(f64::from(fadds(f64::from(global_5), f64::from(field_b0))), f64::from(global_8)), fadds(f64::from(global_5), f64::from(field_b0)), fadds(f64::from(global_3), f64::from(field_b0)), field_b0);
        let global_10 = read_f32(platform::rel(0x80B2_D5CCusize));
        write_f32(this + 0xA18, global_10);
        let global_11 = read_f32(platform::rel(0x80B2_D5D0usize));
        let global_12 = read_f32(platform::rel(0x80B4_93A8usize));
        write_f32(this + 0xA1C, global_12);
        write_f32(this + 0xA20, global_11);
        let global_13 = read_f32(platform::rel(0x80B4_93ACusize));
        write_f32(this + 0xA24, global_13);
        write_f32(this + 0x164, global_10);
        write_f32(this + 0x168, global_12);
        write_f32(this + 0x16C, global_11);
        write_f32(this + 0x170, global_13);
        let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, global_11, global_12, global_10);
        let global_14 = read_u32(0x8042_9F80);
        if global_14 & 0x10 == 0 {
            call3(0x8008_C3E0, (this + 0x974) as u32, this as u32, platform::rel(0x80B2_D568u32));
            let global_15 = u32::from(read_u8(0x8042_9D28));
            write_u8(this + 0xA14, global_15 as u8);
            call1(0x8008_C330, (this + 0x974) as u32);
        }
        call3(0x8008_C3E0, (this + 0x8D0) as u32, this as u32, platform::rel(0x80B2_D58Cu32));
        let global_16 = read_f32(platform::rel(0x80B4_93B0usize));
        write_f32(this + 0xA28, global_16);
        let global_17 = read_f32(platform::rel(0x80B4_93B4usize));
        write_f32(this + 0xA2C, global_17);
        let global_18 = read_f32(platform::rel(0x80B4_93B8usize));
        write_f32(this + 0xA30, global_18);
        let global_19 = read_f32(platform::rel(0x80B4_93BCusize));
        write_f32(this + 0xA34, global_19);
        write_f32(this + 0x8EC, global_16);
        write_f32(this + 0x8F0, global_17);
        write_f32(this + 0x8F4, global_18);
        write_f32(this + 0x8F8, global_19);
        let global_20 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x970, global_20 as u8);
        let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x8D0) as u32, global_18, global_17, global_16);
        let global_21 = read_f32(platform::rel(0x80B2_D5D4usize));
        write_f32(this + 0x7CC, global_21);
        let field_38f = u32::from(read_u8(this + 0x38F));
        write_f32(this + 0x7D0, global_21);
        write_f32(this + 0x7D4, global_21);
        call6(0x8007_FB10, (this + 0x7EC) as u32, this as u32, platform::rel(0x80B7_2640u32), 3, field_38f, (this + 0x7CC) as u32);
        call1(0x8007_F900, (this + 0x7EC) as u32);
        let global_22 = read_f32(platform::rel(0x80B2_D5D4usize));
        let field_ac_3 = read_f32(this + 0xAC);
        write_u8(this + 0x36D, 0);
        write_f32(this + 0xDC, global_22);
        write_f32(this + 0xE0, global_22);
        write_f32(this + 0xE4, global_22);
        write_u16(this + 0x7D8, 0);
        write_u16(this + 0x7DA, 0xC000);
        write_u16(this + 0x7DC, 0);
        write_u16(this + 0x100, 0);
        write_u16(this + 0x102, 0);
        write_u16(this + 0x104, 0);
        write_f32(this + 0xA7C, field_ac_3);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_2550u32), global_22);
        let global_23 = read_f32(platform::rel(0x80B2_D5CCusize));
        let global_24 = read_f32(platform::rel(0x80B2_D5D8usize));
        let global_25 = read_f32(platform::rel(0x80B2_D5DCusize));
        let global_26 = read_f32(platform::rel(0x80B2_D5E0usize));
        write_u8(this + 0xAAE, 0);
        write_u8(this + 0xAAC, 0);
        write_u8(this + 0xAAB, 0);
        write_f32(this + 0xA78, global_23);
        write_f32(this + 0x320, global_23);
        write_f32(this + 0x324, global_24);
        write_f32(this + 0x318, global_25);
        write_f32(this + 0x31C, global_26);
        chosen = 1;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A66FD0` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_8008c380_80a66fd0(this: usize) -> u32 {
    call1(0x8008_C380, (this + 0x8D0) as u32);
    call1(0x8008_C330, (this + 0x8D0) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A6_7E70usize), this as u32);
    let global = read_f32(platform::rel(0x80B4_93A8usize));
    write_f32(this + 0xA1C, global);
    let field_a98 = read_u32(this + 0xA98);
    let global_2 = read_f32(platform::rel(0x80B4_93ACusize));
    let field_a18 = read_f32(this + 0xA18);
    let field_a20 = read_f32(this + 0xA20);
    write_f32(this + 0xA24, global_2);
    write_f32(this + 0x164, field_a18);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, field_a20);
    write_f32(this + 0x170, global_2);
    let global_3 = read_f32(platform::rel(0x80B4_93B0usize));
    write_f32(this + 0xA28, global_3);
    let global_4 = read_f32(platform::rel(0x80B4_93B4usize));
    write_f32(this + 0xA2C, global_4);
    let global_5 = read_f32(platform::rel(0x80B4_93B8usize));
    write_f32(this + 0xA30, global_5);
    let global_6 = read_f32(platform::rel(0x80B4_93BCusize));
    write_f32(this + 0xA34, global_6);
    write_f32(this + 0x8EC, global_3);
    write_f32(this + 0x8F0, global_4);
    write_f32(this + 0x8F4, global_5);
    write_f32(this + 0x8F8, global_6);
    if field_a98 == 0 {
        let method_call = platform::guest_fn!(0x8006_4F50, fn(u32, u32, f32, f32, f32) -> u32);
        method_call(this as u32, 0, global_5, global_4, global_3);
    }
    1
}

/// Runs 29 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A670B0` (`d_enemiesNP`), 696 bytes.
pub unsafe fn step_through_80064af0_80a670b0(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_D5C0usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x2C, field_ac);
    write_f32(stack + 0x30, field_b0);
    write_f32(stack + 0x34, global);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0x24, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0x26, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x28, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x2C) as u32, (stack + 0x24) as u32, 1, field_b0, field_ac);
    let local_3c = read_f32(stack + 0x34);
    let local_38 = read_f32(stack + 0x30);
    let local_34 = read_f32(stack + 0x2C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_34, local_38, local_3c);
    let local_2c = u32::from(read_u16(stack + 0x24));
    write_u16(stack + 0x20, local_2c as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 0x20) as u32);
    let local_2e = u32::from(read_u16(stack + 0x26));
    write_u16(stack + 0x1C, local_2e as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0x1C) as u32);
    let local_30 = u32::from(read_u16(stack + 0x28));
    write_u16(stack + 0x18, local_30 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 0x18) as u32);
    call2(0x8016_A170, (this + 0x54C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x54C) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x54C) as u32, 0);
    let object_54c = read_u32(this + 0x54C) as usize;
    let method = read_u32(object_54c + 0x14) as usize;
    call1(method, (this + 0x54C) as u32);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(stack + 0x2C, field_ac_2);
    let global_2 = read_f32(platform::rel(0x80B2_D5DCusize));
    let field_b0_2 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_D5E4usize));
    write_f32(stack + 0x30, field_b0_2);
    write_f32(stack + 0x2C, fadds(f64::from(field_ac_2), f64::from(global_2)));
    write_f32(stack + 0x34, global_3);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x2C) as u32, (stack + 0x24) as u32, 1, fadds(f64::from(field_ac_2), f64::from(global_2)), field_b0_2);
    let local_3c_2 = read_f32(stack + 0x34);
    let local_38_2 = read_f32(stack + 0x30);
    let local_34_2 = read_f32(stack + 0x2C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_34_2, local_38_2, local_3c_2);
    let local_2c_2 = u32::from(read_u16(stack + 0x24));
    write_u16(stack + 0x14, local_2c_2 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 0x14) as u32);
    let local_2e_2 = u32::from(read_u16(stack + 0x26));
    write_u16(stack + 0x10, local_2e_2 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0x10) as u32);
    let local_30_2 = u32::from(read_u16(stack + 0x28));
    write_u16(stack + 0xC, local_30_2 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 0xC) as u32);
    call2(0x8016_A170, (this + 0x5CC) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x5CC) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x5CC) as u32, 0);
    let object_5cc = read_u32(this + 0x5CC) as usize;
    let method_2 = read_u32(object_5cc + 0x14) as usize;
    call1(method_2, (this + 0x5CC) as u32);
    let field_7c0 = read_f32(this + 0x7C0);
    write_f32(stack + 0x2C, field_7c0);
    let field_7c4 = read_f32(this + 0x7C4);
    write_f32(stack + 0x30, field_7c4);
    let field_7c8 = read_f32(this + 0x7C8);
    write_f32(stack + 0x34, field_7c8);
    let field_7d8 = read_u16(this + 0x7D8) as i16 as u32;
    write_u16(stack + 0x24, field_7d8 as u16);
    let field_7da = read_u16(this + 0x7DA) as i16 as u32;
    write_u16(stack + 0x26, field_7da as u16);
    let field_7dc = read_u16(this + 0x7DC) as i16 as u32;
    write_u16(stack + 0x28, field_7dc as u16);
    call3(0x8006_4AF0, (stack + 0x2C) as u32, (stack + 0x24) as u32, 1);
    let local_3c_3 = read_f32(stack + 0x34);
    let local_38_3 = read_f32(stack + 0x30);
    let local_34_3 = read_f32(stack + 0x2C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_34_3, local_38_3, local_3c_3);
    let local_30_3 = u32::from(read_u16(stack + 0x28));
    write_u16(stack + 8, local_30_3 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_2c_3 = u32::from(read_u16(stack + 0x24));
    write_u16(stack + 4, local_2c_3 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_2e_3 = u32::from(read_u16(stack + 0x26));
    write_u16(stack, local_2e_3 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x58C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x58C) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x58C) as u32, 0);
    let object_58c = read_u32(this + 0x58C) as usize;
    let method_3 = read_u32(object_58c + 0x14) as usize;
    call1(method_3, (this + 0x58C) as u32);
    call1(0x8016_8400, (this + 0x58C) as u32);
    call3(0x8016_8180, (this + 0x58C) as u32, 3, (stack + 0x38) as u32);
    let local_6c = read_f32(stack + 0x64);
    let local_5c = read_f32(stack + 0x54);
    let local_4c = read_f32(stack + 0x44);
    write_f32(this + 0x7E0, local_4c);
    write_f32(this + 0x7E4, local_5c);
    write_f32(this + 0x7E8, local_6c);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A67370` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8007f950_80a67370(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x7EC));
    call1(0x8008_C380, arg3.wrapping_add(0x8D0));
    let global = read_u32(0x8042_9F80);
    if global & 0x10 == 0 {
        call1(0x8008_C380, arg3.wrapping_add(0x974));
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A67810` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_8023b300_80a67810(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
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
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x80B4_9408u32));
    let chosen_2: u32;
    if result_2 == 0 {
        call2(0x8024_18B0, arg5, stack as u32);
        let object_4 = read_u32(this + 4) as usize;
        let local_c = read_f32(stack + 4);
        let field_a78 = read_f32(object_4 + 0xA78);
        write_f32(stack + 4, fadds(f64::from(local_c), f64::from(field_a78)));
        let method_call = platform::guest_fn!(0x8024_1BE0, fn(u32, u32, u32, f32) -> u32);
        let result_4 = method_call(arg5, stack as u32, object_4 as u32, field_a78);
        chosen_2 = result_4;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x80A678B0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_slot_6c_80a678b0(this: usize, arg4: usize) -> u32 {
    let field_2d = u32::from(read_u8(arg4 + 0x2D));
    let chosen: u32;
    if field_2d != 0xF {
        let object_4 = read_u32(arg4 + 4) as usize;
        let object_4_2 = read_u32(this + 4) as usize;
        let field_38c = u32::from(read_u8(object_4 + 0x38C));
        if field_38c != 1 {
            if field_38c != 2 {
                return this as u32;
            }
        }
        let field_43c = read_u32(object_4 + 0x43C);
        let chosen_2: u32;
        if (field_43c as i16 as u32) == 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call2(method, object_4 as u32, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            let field_aae = u32::from(read_u8(object_4_2 + 0xAAE));
            let field_7f4d2a50 = u32::from(read_u8(((field_0 as i8 as u32).wrapping_add(platform::rel(0x80B2_D5B0u32))) as usize));
            write_u8(object_4_2 + 0xAAE, (field_aae | field_7f4d2a50) as u8);
            chosen_2 = field_7f4d2a50;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x80A67940` (`d_enemiesNP`), 140 bytes.
pub unsafe fn call_slot_6c_80a67940(this: usize, arg4: usize) -> u32 {
    let field_2d = u32::from(read_u8(arg4 + 0x2D));
    let chosen: u32;
    if field_2d != 0xF {
        let object_4 = read_u32(arg4 + 4) as usize;
        let field_38c = u32::from(read_u8(object_4 + 0x38C));
        if field_38c != 1 {
            if field_38c != 2 {
                return this as u32;
            }
        }
        let field_43c = read_u32(object_4 + 0x43C);
        let chosen_2: u32;
        if (field_43c as i16 as u32) == 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let object_4_2 = read_u32(this + 4) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call2(method, object_4 as u32, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            let field_aad = u32::from(read_u8(object_4_2 + 0xAAD));
            let field_7f4d2a50 = u32::from(read_u8(((field_0 as i8 as u32).wrapping_add(platform::rel(0x80B2_D5B0u32))) as usize));
            write_u8(object_4_2 + 0xAAD, (field_aad | field_7f4d2a50) as u8);
            chosen_2 = field_7f4d2a50;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x8004DD00`.
///
/// # Original (untabled)
/// - Address: `0x80A679D0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn call_8004dd00_80a679d0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return this as u32;
        }
    }
    let result = call1(0x8004_DD00, object_4 as u32);
    if result == 0 {
        let field_38c_2 = u32::from(read_u8(object_4 + 0x38C));
        if field_38c_2 == 2 {
            let field_58 = read_f32(this + 0x58);
            let field_ac = read_f32(object_4 + 0xAC);
            write_f32(object_4 + 0xAC, fsubs(f64::from(field_ac), f64::from(field_58)));
        } else {
            let field_50 = read_f32(this + 0x50);
            let field_ac_2 = read_f32(object_4 + 0xAC);
            write_f32(object_4 + 0xAC, fsubs(f64::from(field_ac_2), f64::from(field_50)));
        }
    }
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A688F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a688f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68900() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A68950` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80a68950(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_D690usize));
    let global_2 = read_f32(platform::rel(0x80B2_D694usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68970` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68970() {
}

/// Stores 4 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A68980` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_ec_80a68980(this: usize) -> f32 {
    let field_7dc = read_u16(this + 0x7DC) as i16 as u32;
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80B2_D698usize));
    let field_7c0 = read_f32(this + 0x7C0);
    let field_e8 = read_f32(this + 0xE8);
    let field_7c4 = read_f32(this + 0x7C4);
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(global)));
    write_f32(this + 0x7C0, fadds(f64::from(field_7c0), f64::from(field_e8)));
    write_f32(this + 0x7C4, fadds(f64::from(field_7c4), f64::from(fadds(f64::from(field_ec), f64::from(global)))));
    write_u16(this + 0x7DC, field_7dc.wrapping_sub(0x800) as u16);
    fadds(f64::from(field_ec), f64::from(global))
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68a40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68B40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68b40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68B50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68b50() {
}

/// Calls `0x80A68850`.
///
/// # Original (untabled)
/// - Address: `0x80A68B60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a68850_80a68b60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A6_8850usize), arg3);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A68B70` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8008c260_80a68b70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x974), 0xFFFF_FFFF);
        call2(0x8008_C260, arg3.wrapping_add(0x8D0), 0xFFFF_FFFF);
        call2(0x8007_F810, arg3.wrapping_add(0x7EC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x758) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x758), 0);
        }
        call2(0x8016_76A0, arg3.wrapping_add(0x72C), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x700), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x6D4), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x6A8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x67C) != 0 {
            call2(0x8016_7EC0, arg3.wrapping_add(0x67C), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x60C), platform::rel(0x80A0_0360u32), 0x38, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x54C), 0x8016_9D20, 0x40, 3);
        call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A68C80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a68c80() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A68C90` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a68c90() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A68CA0` (`d_enemiesNP`), 880 bytes.
pub unsafe fn step_through_8015f7c0_80a68ca0() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_9710usize));
    let global_2 = read_u32(platform::rel(0x80B4_9714usize));
    let global_3 = read_u32(platform::rel(0x80B4_9718usize));
    let global_4 = read_u32(platform::rel(0x80B4_971Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_9720usize));
    let global_6 = read_u32(platform::rel(0x80B4_9724usize));
    let global_7 = read_u32(platform::rel(0x80B4_9728usize));
    let global_8 = read_u32(platform::rel(0x80B4_972Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_9730usize));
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
    method_call(platform::rel(0x80B7_2550u32), platform::rel(0x80B4_97A0u32), platform::rel(0x80B4_9728u32), global_8, global_7, global_6, global_5, global_4);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    write_u32(platform::rel(0x80B7_2550usize), platform::rel(0x80B4_9814u32));
    write_u32(platform::rel(0x80B7_255Cusize), local_9c);
    write_u32(platform::rel(0x80B7_2560usize), local_a0);
    write_u32(platform::rel(0x80B7_2564usize), local_a4);
    write_u32(platform::rel(0x80B7_2568usize), local_90);
    write_u32(platform::rel(0x80B7_256Cusize), local_94);
    write_u32(platform::rel(0x80B7_2570usize), local_98);
    write_u32(platform::rel(0x80B7_2574usize), local_84);
    write_u32(platform::rel(0x80B7_2578usize), local_88);
    write_u32(platform::rel(0x80B7_257Cusize), local_8c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2550u32), platform::rel(0x80A6_9010u32), platform::rel(0x80B7_2540u32), local_88, local_84, local_98, local_94, local_90);
    let global_10 = read_u32(platform::rel(0x80B4_9734usize));
    let global_11 = read_u32(platform::rel(0x80B4_9738usize));
    let global_12 = read_u32(platform::rel(0x80B4_973Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_9740usize));
    let global_14 = read_u32(platform::rel(0x80B4_9744usize));
    let global_15 = read_u32(platform::rel(0x80B4_9748usize));
    let global_16 = read_u32(platform::rel(0x80B4_974Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_9750usize));
    let global_18 = read_u32(platform::rel(0x80B4_9754usize));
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
    method_call(platform::rel(0x80B7_2590u32), platform::rel(0x80B4_97BCu32), platform::rel(0x80B4_974Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    write_u32(platform::rel(0x80B7_2590usize), platform::rel(0x80B4_9814u32));
    write_u32(platform::rel(0x80B7_259Cusize), local_78);
    write_u32(platform::rel(0x80B7_25A0usize), local_7c);
    write_u32(platform::rel(0x80B7_25A4usize), local_80);
    write_u32(platform::rel(0x80B7_25A8usize), local_6c);
    write_u32(platform::rel(0x80B7_25ACusize), local_70);
    write_u32(platform::rel(0x80B7_25B0usize), local_74);
    write_u32(platform::rel(0x80B7_25B4usize), local_60);
    write_u32(platform::rel(0x80B7_25B8usize), local_64);
    write_u32(platform::rel(0x80B7_25BCusize), local_68);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2590u32), platform::rel(0x80A6_9010u32), platform::rel(0x80B7_2580u32), local_64, local_60, local_74, local_70, local_6c);
    let global_19 = read_u32(platform::rel(0x80B4_9758usize));
    let global_20 = read_u32(platform::rel(0x80B4_975Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_9760usize));
    let global_22 = read_u32(platform::rel(0x80B4_9764usize));
    let global_23 = read_u32(platform::rel(0x80B4_9768usize));
    let global_24 = read_u32(platform::rel(0x80B4_976Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_9770usize));
    let global_26 = read_u32(platform::rel(0x80B4_9774usize));
    let global_27 = read_u32(platform::rel(0x80B4_9778usize));
    write_u32(stack + 0x34, global_19);
    write_u32(stack + 0x38, global_20);
    write_u32(stack + 0x3C, global_21);
    write_u32(stack + 0x40, global_22);
    write_u32(stack + 0x44, global_23);
    write_u32(stack + 0x48, global_24);
    write_u32(stack + 0x4C, global_25);
    write_u32(stack + 0x50, global_26);
    write_u32(stack + 0x54, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_25D0u32), platform::rel(0x80B4_97D8u32), platform::rel(0x80B4_9770u32), global_26, global_25, global_24, global_23, global_22);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    write_u32(platform::rel(0x80B7_25D0usize), platform::rel(0x80B4_9814u32));
    write_u32(platform::rel(0x80B7_25DCusize), local_54);
    write_u32(platform::rel(0x80B7_25E0usize), local_58);
    write_u32(platform::rel(0x80B7_25E4usize), local_5c);
    write_u32(platform::rel(0x80B7_25E8usize), local_48);
    write_u32(platform::rel(0x80B7_25ECusize), local_4c);
    write_u32(platform::rel(0x80B7_25F0usize), local_50);
    write_u32(platform::rel(0x80B7_25F4usize), local_3c);
    write_u32(platform::rel(0x80B7_25F8usize), local_40);
    write_u32(platform::rel(0x80B7_25FCusize), local_44);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_25D0u32), platform::rel(0x80A6_9010u32), platform::rel(0x80B7_25C0u32), local_40, local_3c, local_50, local_4c, local_48);
    let global_28 = read_u32(platform::rel(0x80B4_977Cusize));
    let global_29 = read_u32(platform::rel(0x80B4_9780usize));
    let global_30 = read_u32(platform::rel(0x80B4_9784usize));
    let global_31 = read_u32(platform::rel(0x80B4_9788usize));
    let global_32 = read_u32(platform::rel(0x80B4_978Cusize));
    let global_33 = read_u32(platform::rel(0x80B4_9790usize));
    let global_34 = read_u32(platform::rel(0x80B4_9794usize));
    let global_35 = read_u32(platform::rel(0x80B4_9798usize));
    let global_36 = read_u32(platform::rel(0x80B4_979Cusize));
    write_u32(stack + 0x10, global_28);
    write_u32(stack + 0x14, global_29);
    write_u32(stack + 0x18, global_30);
    write_u32(stack + 0x1C, global_31);
    write_u32(stack + 0x20, global_32);
    write_u32(stack + 0x24, global_33);
    write_u32(stack + 0x28, global_34);
    write_u32(stack + 0x2C, global_35);
    write_u32(stack + 0x30, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2610u32), platform::rel(0x80B4_97F8u32), platform::rel(0x80B4_9794u32), global_35, global_34, global_33, global_32, global_31);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u32(platform::rel(0x80B7_2610usize), platform::rel(0x80B4_9814u32));
    write_u32(platform::rel(0x80B7_261Cusize), local_30);
    write_u32(platform::rel(0x80B7_2620usize), local_34);
    write_u32(platform::rel(0x80B7_2624usize), local_38);
    write_u32(platform::rel(0x80B7_2628usize), local_24);
    write_u32(platform::rel(0x80B7_262Cusize), local_28);
    write_u32(platform::rel(0x80B7_2630usize), local_2c);
    write_u32(platform::rel(0x80B7_2634usize), global_28);
    write_u32(platform::rel(0x80B7_2638usize), local_1c);
    write_u32(platform::rel(0x80B7_263Cusize), local_20);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2610u32), platform::rel(0x80A6_9010u32), platform::rel(0x80B7_2600u32), local_1c, global_28, local_2c, local_28, local_24);
    let global_37 = read_f32(platform::rel(0x80B2_D6B8usize));
    let global_38 = read_f32(platform::rel(0x80B2_D5B8usize));
    let global_39 = read_f32(platform::rel(0x80B2_D5CCusize));
    write_f32(platform::rel(0x80B7_2640usize), global_37);
    write_f32(platform::rel(0x80B7_2644usize), global_38);
    write_f32(platform::rel(0x80B7_2648usize), global_38);
    write_f32(platform::rel(0x80B7_264Cusize), global_39);
    write_f32(stack + 8, global_37);
    write_f32(stack + 0xC, global_38);
    write_f32(stack, global_38);
    write_f32(stack + 4, global_39);
    platform::rel(0x80B7_2640u32)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A69070` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a69070(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A69100` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a69100(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A69450` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8008c3e0_80a69450(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_D710usize));
    let global_2 = read_f32(platform::rel(0x80B2_D718usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xB4, global_2);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D6C0u32), global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x5F0) as u32, this as u32, platform::rel(0x80B2_D6E4u32));
    let global_3 = read_f32(platform::rel(0x80B2_D71Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_D720usize));
    let global_5 = read_f32(platform::rel(0x80B2_D724usize));
    let global_6 = read_f32(platform::rel(0x80B2_D710usize));
    write_u8(this + 0x68E, 3);
    write_f32(this + 0x630, global_3);
    write_f32(this + 0x634, global_4);
    write_f32(this + 0x638, global_5);
    write_f32(this + 0x63C, global_6);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x5F0) as u32, global_5, global_4, global_3);
    result_4
}

/// Calls `0x800D8C60`.
///
/// # Original (untabled)
/// - Address: `0x80A69500` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_800d8c60_80a69500() -> u32 {
    let global = read_u32(0x8042_A008);
    let result = call5(0x800D_8C60, global, 0xC, 5, 0, 0);
    result
}

/// Calls `0x80A69670`.
///
/// # Original (untabled)
/// - Address: `0x80A69C70` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_80a69670_80a69c70(this: usize) -> u32 {
    let field_694 = read_u32(this + 0x694);
    if field_694 != 0 {
        call1(platform::rel(0x80A6_9670usize), this as u32);
    }
    let global = read_f32(platform::rel(0x80B2_D714usize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x360, 1);
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A69CC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a69cc0() {
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A69E10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80a69e10(this: usize) {
    let global = read_f32(platform::rel(0x80B2_D714usize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A69E20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a69e20() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A69E30` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80a69a00_80a69e30(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B8) as usize;
    let result = call1(method, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_10c = read_f32(this + 0x10C);
    let field_694 = read_u32(this + 0x694);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_10c)));
    let chosen: u32;
    if field_694 != 0 {
        let method_call = platform::guest_fn!(platform::rel(0x80A6_9A00usize), fn(u32, f32) -> u32);
        let result_2 = method_call(this as u32, field_b0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5e8 = read_f32(this + 0x5E8);
    let chosen_2: u32;
    if field_b0_2 >= field_5e8 {
        let field_69c = read_u32(this + 0x69C);
        write_f32(this + 0xB0, field_5e8);
        write_u16(this + 0x500, field_69c as u16);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, 0x8035_3BA4, field_b0_2);
        chosen_2 = result_3;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A69ED0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a69ed0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A69EE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a69ee0() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A69EF0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a69ef0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_D714usize));
    global
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A69F00` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a69f00(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    0
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A69F30` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a69f30(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A69F60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a69f60() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A69F70` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a69f70() -> u32 {
    0
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x80A69F80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_40_80a69f80() -> u32 {
    0x28
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A69F90` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_0_80a69f90(this: usize, arg4: usize) -> f32 {
    let field_b0 = read_f32(arg4 + 0xB0);
    let global = read_f32(platform::rel(0x80B2_D740usize));
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_ac = read_f32(arg4 + 0xAC);
    write_f32(this, field_ac);
    write_f32(this + 4, fadds(f64::from(global), f64::from(field_b0)));
    write_f32(this + 8, field_b4);
    global
}

/// Stores 4 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80A69FC0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_164_80a69fc0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_D714usize));
    let global_2 = read_f32(platform::rel(0x80B2_D744usize));
    let global_3 = read_f32(platform::rel(0x80B2_D728usize));
    let global_4 = read_f32(platform::rel(0x80B2_D748usize));
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global_4);
    global_3
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A69FF0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn query_bc_80a69ff0(this: usize) -> f32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    -(fsubs(f64::from(field_b0), f64::from(field_bc)))
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6A010` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_8008c260_80a6a010(arg3: u32, arg4: u32) {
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
/// - Address: `0x80A6A0B0` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80a6a360_80a6a0b0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_9B70usize));
    let global_2 = read_u32(platform::rel(0x80B4_9B74usize));
    let global_3 = read_u32(platform::rel(0x80B4_9B78usize));
    let global_4 = read_u32(platform::rel(0x80B4_9B7Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_9B80usize));
    let global_6 = read_u32(platform::rel(0x80B4_9B84usize));
    let global_7 = read_u32(platform::rel(0x80B4_9B88usize));
    let global_8 = read_u32(platform::rel(0x80B4_9B8Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_9B90usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_A360usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_9B88u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_266Cu32), platform::rel(0x80B4_9BB8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_2678usize), local_44);
    write_u32(platform::rel(0x80B7_267Cusize), local_48);
    write_u32(platform::rel(0x80B7_2680usize), local_4c);
    write_u32(platform::rel(0x80B7_2684usize), local_38);
    write_u32(platform::rel(0x80B7_2688usize), local_3c);
    write_u32(platform::rel(0x80B7_268Cusize), local_40);
    write_u32(platform::rel(0x80B7_2690usize), local_2c);
    write_u32(platform::rel(0x80B7_2694usize), local_30);
    write_u32(platform::rel(0x80B7_2698usize), local_34);
    write_u32(platform::rel(0x80B7_266Cusize), platform::rel(0x80B4_9C10u32));
    write_u32(platform::rel(0x80B7_269Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_266Cu32), platform::rel(0x80A6_A2F0u32), platform::rel(0x80B7_2660u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B4_9B94usize));
    let global_11 = read_u32(platform::rel(0x80B4_9B98usize));
    let global_12 = read_u32(platform::rel(0x80B4_9B9Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_9BA0usize));
    let global_14 = read_u32(platform::rel(0x80B4_9BA4usize));
    let global_15 = read_u32(platform::rel(0x80B4_9BA8usize));
    let global_16 = read_u32(platform::rel(0x80B4_9BACusize));
    let global_17 = read_u32(platform::rel(0x80B4_9BB0usize));
    let global_18 = read_u32(platform::rel(0x80B4_9BB4usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_A350usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B4_9BACu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_26ACu32), platform::rel(0x80B4_9BE4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_26B8usize), local_20);
    write_u32(platform::rel(0x80B7_26BCusize), local_24);
    write_u32(platform::rel(0x80B7_26C0usize), local_28);
    write_u32(platform::rel(0x80B7_26C4usize), local_14);
    write_u32(platform::rel(0x80B7_26C8usize), local_18);
    write_u32(platform::rel(0x80B7_26CCusize), local_1c);
    write_u32(platform::rel(0x80B7_26D0usize), local_8);
    write_u32(platform::rel(0x80B7_26D4usize), local_c);
    write_u32(platform::rel(0x80B7_26D8usize), local_10);
    write_u32(platform::rel(0x80B7_26ACusize), platform::rel(0x80B4_9C10u32));
    write_u32(platform::rel(0x80B7_26DCusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_26ACu32), platform::rel(0x80A6_A2F0u32), platform::rel(0x80B7_26A0u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6A370` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a6a450_80a6a370(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A6_A450usize), field_30);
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
/// - Address: `0x80A6A5C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6a5c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6A910` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8008c3e0_80a6a910(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_D7C8usize));
    let global_2 = read_f32(platform::rel(0x80B2_D7D0usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x104, 0x8000);
    write_f32(this + 0xB4, global_2);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D778u32), global);
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x5F0) as u32, this as u32, platform::rel(0x80B2_D79Cu32));
    let global_3 = read_f32(platform::rel(0x80B2_D7D4usize));
    let global_4 = read_f32(platform::rel(0x80B2_D7C8usize));
    let global_5 = read_f32(platform::rel(0x80B2_D7D8usize));
    let global_6 = read_f32(platform::rel(0x80B2_D7DCusize));
    write_u8(this + 0x68E, 3);
    write_f32(this + 0x630, global_3);
    write_f32(this + 0x634, global_4);
    write_f32(this + 0x638, global_5);
    write_f32(this + 0x63C, global_6);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x5F0) as u32, global_5, global_4, global_3);
    result_4
}

/// Calls `0x800D8C60`.
///
/// # Original (untabled)
/// - Address: `0x80A6AA40` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_800d8c60_80a6aa40() -> u32 {
    let global = read_u32(0x8042_A008);
    let result = call5(0x800D_8C60, global, 0xC, 5, 0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6B130` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6b130() {
}

/// Calls `0x80A6AB30`.
///
/// # Original (untabled)
/// - Address: `0x80A6B140` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_80a6ab30_80a6b140(this: usize) -> u32 {
    let field_694 = read_u32(this + 0x694);
    if field_694 != 0 {
        call1(platform::rel(0x80A6_AB30usize), this as u32);
    }
    let global = read_f32(platform::rel(0x80B2_D7CCusize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x360, 1);
    platform::rel(0x80B3_0000u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6B190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6b190() {
}

/// Stores to `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A6B2E0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_10c_80a6b2e0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_D7CCusize));
    write_f32(this + 0x10C, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6B2F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6b2f0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6B300` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80a6aec0_80a6b300(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B8) as usize;
    let result = call1(method, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_10c = read_f32(this + 0x10C);
    let field_694 = read_u32(this + 0x694);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(field_10c)));
    let chosen: u32;
    if field_694 != 0 {
        let method_call = platform::guest_fn!(platform::rel(0x80A6_AEC0usize), fn(u32, f32) -> u32);
        let result_2 = method_call(this as u32, field_b0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    let field_b0_2 = read_f32(this + 0xB0);
    let field_5e8 = read_f32(this + 0x5E8);
    let chosen_2: u32;
    if field_b0_2 <= field_5e8 {
        let field_69c = read_u32(this + 0x69C);
        write_f32(this + 0xB0, field_5e8);
        write_u16(this + 0x500, field_69c as u16);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        let result_3 = method_call(this as u32, 0x8035_3BA4, field_b0_2);
        chosen_2 = result_3;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x80A6B3A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_40_80a6b3a0() -> u32 {
    0x28
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A6B3B0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_0_80a6b3b0(this: usize, arg4: usize) -> f32 {
    let field_b0 = read_f32(arg4 + 0xB0);
    let global = read_f32(platform::rel(0x80B2_D7F8usize));
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_ac = read_f32(arg4 + 0xAC);
    write_f32(this, field_ac);
    write_f32(this + 4, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(this + 8, field_b4);
    field_b0
}

/// Stores 4 fields, starting at `+0x164`.
///
/// # Original (untabled)
/// - Address: `0x80A6B3E0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_164_80a6b3e0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_D7CCusize));
    let global_2 = read_f32(platform::rel(0x80B2_D7FCusize));
    let global_3 = read_f32(platform::rel(0x80B2_D7E0usize));
    let global_4 = read_f32(platform::rel(0x80B2_D800usize));
    write_f32(this + 0x164, global);
    write_f32(this + 0x168, global_2);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global_4);
    global_3
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80A6B410` (`d_enemiesNP`), 16 bytes.
pub unsafe fn query_bc_80a6b410(this: usize) -> f32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_bc = read_f32(this + 0xBC);
    fsubs(f64::from(field_b0), f64::from(field_bc))
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6B4C0` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80a6b770_80a6b4c0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_9FA0usize));
    let global_2 = read_u32(platform::rel(0x80B4_9FA4usize));
    let global_3 = read_u32(platform::rel(0x80B4_9FA8usize));
    let global_4 = read_u32(platform::rel(0x80B4_9FACusize));
    let global_5 = read_u32(platform::rel(0x80B4_9FB0usize));
    let global_6 = read_u32(platform::rel(0x80B4_9FB4usize));
    let global_7 = read_u32(platform::rel(0x80B4_9FB8usize));
    let global_8 = read_u32(platform::rel(0x80B4_9FBCusize));
    let global_9 = read_u32(platform::rel(0x80B4_9FC0usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_B770usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_9FB8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_26ECu32), platform::rel(0x80B4_9FE8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_26F8usize), local_44);
    write_u32(platform::rel(0x80B7_26FCusize), local_48);
    write_u32(platform::rel(0x80B7_2700usize), local_4c);
    write_u32(platform::rel(0x80B7_2704usize), local_38);
    write_u32(platform::rel(0x80B7_2708usize), local_3c);
    write_u32(platform::rel(0x80B7_270Cusize), local_40);
    write_u32(platform::rel(0x80B7_2710usize), local_2c);
    write_u32(platform::rel(0x80B7_2714usize), local_30);
    write_u32(platform::rel(0x80B7_2718usize), local_34);
    write_u32(platform::rel(0x80B7_26ECusize), platform::rel(0x80B4_A040u32));
    write_u32(platform::rel(0x80B7_271Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_26ECu32), platform::rel(0x80A6_B700u32), platform::rel(0x80B7_26E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B4_9FC4usize));
    let global_11 = read_u32(platform::rel(0x80B4_9FC8usize));
    let global_12 = read_u32(platform::rel(0x80B4_9FCCusize));
    let global_13 = read_u32(platform::rel(0x80B4_9FD0usize));
    let global_14 = read_u32(platform::rel(0x80B4_9FD4usize));
    let global_15 = read_u32(platform::rel(0x80B4_9FD8usize));
    let global_16 = read_u32(platform::rel(0x80B4_9FDCusize));
    let global_17 = read_u32(platform::rel(0x80B4_9FE0usize));
    let global_18 = read_u32(platform::rel(0x80B4_9FE4usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_B760usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B4_9FDCu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_272Cu32), platform::rel(0x80B4_A014u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_2738usize), local_20);
    write_u32(platform::rel(0x80B7_273Cusize), local_24);
    write_u32(platform::rel(0x80B7_2740usize), local_28);
    write_u32(platform::rel(0x80B7_2744usize), local_14);
    write_u32(platform::rel(0x80B7_2748usize), local_18);
    write_u32(platform::rel(0x80B7_274Cusize), local_1c);
    write_u32(platform::rel(0x80B7_2750usize), local_8);
    write_u32(platform::rel(0x80B7_2754usize), local_c);
    write_u32(platform::rel(0x80B7_2758usize), local_10);
    write_u32(platform::rel(0x80B7_272Cusize), platform::rel(0x80B4_A040u32));
    write_u32(platform::rel(0x80B7_275Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_272Cu32), platform::rel(0x80A6_B700u32), platform::rel(0x80B7_2720u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6B780` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a6b860_80a6b780(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A6_B860usize), field_30);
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
/// - Address: `0x80A6B9D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6b9d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6BB50` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_80a6c0e0_80a6bb50(this: usize) -> u32 {
    let global = u32::from(read_u8(0x8042_9D28));
    if global != 0 {
        let global_2 = read_f32(platform::rel(0x80B2_D86Cusize));
        write_f32(this + 0xB4, global_2);
    } else {
        let field_4 = read_u32(this + 4);
        if (field_4 >> 8) & 0xF != 0 {
            let global_3 = read_f32(platform::rel(0x80B2_D870usize));
            write_f32(this + 0xB4, global_3);
        } else {
            let global_4 = read_f32(platform::rel(0x80B2_D874usize));
            write_f32(this + 0xB4, global_4);
        }
    }
    let field_38e = u32::from(read_u8(this + 0x38E));
    write_u8(this + 0x38E, (field_38e & 0xF7) as u8);
    call1(platform::rel(0x80A6_C0E0usize), this as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_D848u32));
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_5 = read_f32(platform::rel(0x80B2_D878usize));
    let global_6 = read_f32(platform::rel(0x80B2_D87Cusize));
    let global_7 = read_f32(platform::rel(0x80B2_D880usize));
    let global_8 = read_f32(platform::rel(0x80B2_D83Cusize));
    let global_9 = read_f32(platform::rel(0x80B2_D838usize));
    let global_10 = read_f32(platform::rel(0x80B2_D844usize));
    let global_11 = read_f32(platform::rel(0x80B2_D840usize));
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    write_f32(this + 0xD0, global_6);
    write_f32(this + 0xD4, global_7);
    write_f32(this + 0xD8, global_6);
    write_u8(this + 0x36D, 2);
    write_u8(this + 0x124, 0);
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_11);
    write_f32(this + 0x31C, global_10);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_2770u32), platform::rel(0x80B2_D838u32), 2, global_6, global_5, global_10, global_11, global_8, global_9);
    write_u8(this + 0x622, 0xFF);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6BC80` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a6bc80(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6BCD0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a6bd30_80a6bcd0(this: usize) -> u32 {
    let field_124 = u32::from(read_u8(this + 0x124));
    if field_124 != 0 {
        call1(platform::rel(0x80A6_BD30usize), this as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A6BD20` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a6bd20() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6C2D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6c2d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6C2E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6c2e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6C3C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6c3c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6C3D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6c3d0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6C460` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80165e70_80a6c460(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_5E70, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6C500` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80a6c500() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_A3A8usize));
    let global_2 = read_u32(platform::rel(0x80B4_A3ACusize));
    let global_3 = read_u32(platform::rel(0x80B4_A3B0usize));
    let global_4 = read_u32(platform::rel(0x80B4_A3B4usize));
    let global_5 = read_u32(platform::rel(0x80B4_A3B8usize));
    let global_6 = read_u32(platform::rel(0x80B4_A3BCusize));
    let global_7 = read_u32(platform::rel(0x80B4_A3C0usize));
    let global_8 = read_u32(platform::rel(0x80B4_A3C4usize));
    let global_9 = read_u32(platform::rel(0x80B4_A3C8usize));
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
    method_call(platform::rel(0x80B7_2770u32), platform::rel(0x80B4_A3F0u32), platform::rel(0x80B4_A3C0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_2770usize), platform::rel(0x80B4_A430u32));
    write_u32(platform::rel(0x80B7_277Cusize), local_44);
    write_u32(platform::rel(0x80B7_2780usize), local_48);
    write_u32(platform::rel(0x80B7_2784usize), local_4c);
    write_u32(platform::rel(0x80B7_2788usize), local_38);
    write_u32(platform::rel(0x80B7_278Cusize), local_3c);
    write_u32(platform::rel(0x80B7_2790usize), local_40);
    write_u32(platform::rel(0x80B7_2794usize), local_2c);
    write_u32(platform::rel(0x80B7_2798usize), local_30);
    write_u32(platform::rel(0x80B7_279Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2770u32), platform::rel(0x80A6_C6C0u32), platform::rel(0x80B7_2760u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B4_A3CCusize));
    let global_11 = read_u32(platform::rel(0x80B4_A3D0usize));
    let global_12 = read_u32(platform::rel(0x80B4_A3D4usize));
    let global_13 = read_u32(platform::rel(0x80B4_A3D8usize));
    let global_14 = read_u32(platform::rel(0x80B4_A3DCusize));
    let global_15 = read_u32(platform::rel(0x80B4_A3E0usize));
    let global_16 = read_u32(platform::rel(0x80B4_A3E4usize));
    let global_17 = read_u32(platform::rel(0x80B4_A3E8usize));
    let global_18 = read_u32(platform::rel(0x80B4_A3ECusize));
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
    method_call(platform::rel(0x80B7_27B0u32), platform::rel(0x80B4_A410u32), platform::rel(0x80B4_A3E4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_27B0usize), platform::rel(0x80B4_A430u32));
    write_u32(platform::rel(0x80B7_27BCusize), local_20);
    write_u32(platform::rel(0x80B7_27C0usize), local_24);
    write_u32(platform::rel(0x80B7_27C4usize), local_28);
    write_u32(platform::rel(0x80B7_27C8usize), local_14);
    write_u32(platform::rel(0x80B7_27CCusize), local_18);
    write_u32(platform::rel(0x80B7_27D0usize), local_1c);
    write_u32(platform::rel(0x80B7_27D4usize), global_10);
    write_u32(platform::rel(0x80B7_27D8usize), local_c);
    write_u32(platform::rel(0x80B7_27DCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_27B0u32), platform::rel(0x80A6_C6C0u32), platform::rel(0x80B7_27A0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6C720` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a6c720(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A6C7B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6c7b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6CBB0` (`d_enemiesNP`), 356 bytes.
pub unsafe fn step_through_80a6c8c0_80a6cbb0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80A6_C8C0usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_D908usize));
    let global_2 = read_f32(platform::rel(0x80B2_D928usize));
    let global_3 = read_f32(platform::rel(0x80B2_D92Cusize));
    let global_4 = read_f32(platform::rel(0x80B2_D930usize));
    write_u16(this + 0x104, 0);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_4);
    write_u32(stack, 0x80);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x46C) as u32, 0x40, 0x20, 2, 0x800, 0, 0, 8, global_3, global_2, global);
    call1(platform::rel(0x80A6_CA80usize), this as u32);
    let global_5 = read_f32(platform::rel(0x80B2_D908usize));
    let global_6 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x456, global_6 as u8);
    let global_7 = read_f32(platform::rel(0x80B2_D934usize));
    let global_8 = read_f32(platform::rel(0x80B2_D938usize));
    let global_9 = read_f32(platform::rel(0x80B2_D93Cusize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x40C) as u32, this as u32, 0, 1, 0, global_5, global_5, global_7, global_8, global_9);
    call1(0x800D_AE80, (this + 0x40C) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global_10 = read_f32(platform::rel(0x80B2_D92Cusize));
    let global_11 = read_f32(platform::rel(0x80B2_D908usize));
    let global_12 = read_f32(platform::rel(0x80B2_D8F0usize));
    let global_13 = read_f32(platform::rel(0x80B2_D8F4usize));
    write_f32(this + 0x480, fsubs(f64::from(field_b0), f64::from(global_10)));
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xF8, global_12);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0xF4, global_11);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xFC, global_11);
    write_f32(this + 0x114, global_13);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, platform::rel(0x80B2_D8F0u32), field_ac, field_b0_2, field_b4, global_13);
    call2(0x8016_A170, (this + 0x400) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x400) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x400) as u32, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x80B7_2810u32));
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6CD20` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_80064f50_80a6cd20(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        write_u16(this + 0x47A, 0x100);
        write_u16(this + 0x470, 0x10);
        write_u16(this + 0x472, 1);
        write_u16(this + 0x476, 0x20);
        write_u16(this + 0x478, 0x10);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call3(method_2, (this + 0x394) as u32, 1, 0x10);
        let field_484 = u32::from(read_u8(this + 0x484));
        if field_484 != 0 {
            let field_47a = read_u16(this + 0x47A) as i16 as u32;
            write_u16(this + 0x46C, field_47a as u16);
        }
        write_u8(this + 0x484, 0);
        call1(0x800D_F890, (this + 0x46C) as u32);
        call1(platform::rel(0x80A6_CA80usize), this as u32);
        call1(platform::rel(0x80A6_CAB0usize), this as u32);
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x44C, field_104 as u16);
        let object_40c = read_u32(this + 0x40C) as usize;
        let method = read_u32(object_40c + 0xC) as usize;
        call1(method, (this + 0x40C) as u32);
    }
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6CDF0` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_80064af0_80a6cdf0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x10, field_ac);
    write_f32(stack + 0x14, field_b0);
    write_f32(stack + 0x18, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 8, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0xA, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0xC, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, (stack + 8) as u32, 1, field_b0, field_ac);
    let local_20 = read_f32(stack + 0x18);
    let local_1c = read_f32(stack + 0x14);
    let local_18 = read_f32(stack + 0x10);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_18, local_1c, local_20);
    let field_100_2 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100_2 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let field_104_2 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104_2 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x3F4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F4) as u32, (this + 0xDC) as u32);
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method_2 = read_u32(object_3f4 + 0x14) as usize;
    call1(method_2, (this + 0x3F4) as u32);
    call3(0x8016_A0F0, (this + 0x400) as u32, 2, 1);
    let object_400 = read_u32(this + 0x400) as usize;
    let method = read_u32(object_400 + 0x14) as usize;
    call1(method, (this + 0x400) as u32);
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80A6CEF0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80a6cef0(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x40C));
    1
}

/// Writes fixed values, starting at `+0x486`.
///
/// # Original (untabled)
/// - Address: `0x80A6CF20` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_486_80a6cf20(this: usize) {
    write_u8(this + 0x486, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6CF30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6cf30() {
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A6D030` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a6d030(this: usize) {
    let global = read_f32(platform::rel(0x80B2_D908usize));
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6D040` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6d040() {
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80A6D0C0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_800daed0_80a6d0c0(this: usize) -> u32 {
    let field_480 = read_f32(this + 0x480);
    write_f32(this + 0xB0, field_480);
    let result = call1(0x800D_AED0, (this + 0x40C) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6D0D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6d0d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6D0E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6d0e0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6D0F0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_800dae00_80a6d0f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x40C) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x40C), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x400), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6D460` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a6d460(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A6D4F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6d4f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6DC50` (`d_enemiesNP`), 412 bytes.
pub unsafe fn step_through_80a6d600_80a6dc50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80A6_D600usize), this as u32);
    let global = u32::from(read_u8(platform::rel(0x80B7_2910usize)));
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(0x8042_BB08);
        let global_3 = read_f32(platform::rel(0x80B2_D9B0usize));
        let global_4 = read_f32(0x8042_BB0C);
        write_f32(platform::rel(0x80B7_2900usize), global_4);
        write_f32(platform::rel(0x80B7_2904usize), global_4);
        write_f32(platform::rel(0x80B7_2908usize), fadds(f64::from(global_3), f64::from(global_2)));
        write_f32(platform::rel(0x80B7_290Cusize), fadds(f64::from(global_3), f64::from(global_2)));
        write_u8(platform::rel(0x80B7_2910usize), 1);
    }
    let field_4 = read_u32(this + 4);
    let global_5 = read_f32(platform::rel(0x80B2_D978usize));
    let global_6 = read_f32(platform::rel(0x80B2_D9B8usize));
    let global_7 = read_f32(platform::rel(0x80B2_D9B4usize));
    let global_8 = read_f32(platform::rel(0x80B7_2900usize));
    let global_9 = read_f32(platform::rel(0x80B7_2904usize));
    let global_10 = read_f32(platform::rel(0x80B7_2908usize));
    let global_11 = read_f32(platform::rel(0x80B7_290Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_7f4d2658 = u32::from(read_u16(((field_4.rotate_left(1) & 6).wrapping_add(platform::rel(0x80B2_D9A8u32))) as usize));
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x338, global_8);
    write_f32(this + 0x33C, global_9);
    write_f32(this + 0x340, global_10);
    write_f32(this + 0x344, global_11);
    write_f32(this + 0xDC, global_6);
    write_f32(this + 0xE0, global_6);
    write_f32(this + 0xE4, global_6);
    write_f32(this + 0x480, field_b0);
    write_f32(this + 0x484, global_5);
    write_f32(this + 0x488, global_5);
    write_f32(this + 0x48C, global_5);
    write_u16(this + 0x492, field_7f4d2658 as u16);
    write_u16(this + 0x496, 0);
    write_u16(this + 0x490, 0);
    let method_call = platform::guest_fn!(platform::rel(0x80A6_D6E0usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_7f4d2658, field_4.rotate_left(1) & 6, platform::rel(0x80B7_2900u32), global_6, global_11, global_10, global_9, global_8, global_7, global_5);
    write_u32(stack, 0x80);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x46C) as u32, 0x40, 0x20, 2, 0x800, 0, 0, 8);
    let global_12 = read_f32(platform::rel(0x80B2_D978usize));
    let global_13 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x456, global_13 as u8);
    let global_14 = read_f32(platform::rel(0x80B2_D9BCusize));
    let global_15 = read_f32(platform::rel(0x80B2_D9C0usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x40C) as u32, this as u32, 0, 1, 0, global_12, global_12, global_12, global_14, global_15);
    write_u32(this + 0x448, 4);
    call1(0x800D_AE80, (this + 0x40C) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x80B7_28D0u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6DDF0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_80064f50_80a6ddf0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        write_u16(this + 0x47A, 0x80);
        write_u16(this + 0x470, 0x10);
        write_u16(this + 0x472, 1);
        write_u16(this + 0x476, 0x20);
        write_u16(this + 0x478, 0x10);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call3(method, (this + 0x394) as u32, 1, 0x10);
        call1(0x800D_F890, (this + 0x46C) as u32);
        let field_490 = read_u16(this + 0x490) as i16 as u32;
        write_u16(this + 0x44C, field_490 as u16);
        let object_40c = read_u32(this + 0x40C) as usize;
        let method_2 = read_u32(object_40c + 0xC) as usize;
        call1(method_2, (this + 0x40C) as u32);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E000` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800daed0_80a6e000(this: usize) -> u32 {
    let result = call1(0x800D_AED0, (this + 0x40C) as u32);
    let result_2 = call1(0x8016_A5D0, result);
    let field_3e8 = read_u32(this + 0x3E8);
    if field_3e8 != result_2 {
        let object_400 = read_u32(this + 0x400) as usize;
        let method = read_u32(object_400 + 0x10) as usize;
        call1(method, (this + 0x400) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6E060` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6e060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6E070` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6e070() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E3B0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a6e3b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A6E440` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6e440(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E560` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_80a6e680_80a6e560(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80A6_E680usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_DA0Cusize));
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(0x8042_BB08);
    let global_3 = read_f32(0x8042_BB0C);
    let global_4 = read_f32(platform::rel(0x80B2_DA14usize));
    let field_7f4d25f8 = read_u16(((field_4.rotate_left(29) & 2).wrapping_add(platform::rel(0x80B2_DA08u32))) as usize) as i16 as u32;
    let field_7f4d2600 = read_u16(((field_4.rotate_left(1) & 6).wrapping_add(platform::rel(0x80B2_DA00u32))) as usize) as i16 as u32;
    let global_5 = read_f32(platform::rel(0x80B2_DA10usize));
    write_f32(this + 0xDC, global);
    let global_6 = read_f32(platform::rel(0x80B2_DA18usize));
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, fadds(f64::from(global_5), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(global_5), f64::from(global_2)));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_6);
    write_f32(this + 0x338, global_3);
    write_f32(this + 0x33C, global_3);
    write_f32(this + 0x340, fadds(f64::from(global_5), f64::from(global_2)));
    write_f32(this + 0x344, fadds(f64::from(global_5), f64::from(global_2)));
    write_u16(this + 0x5D4, field_7f4d25f8 as u16);
    write_u16(this + 0x104, field_7f4d2600 as u16);
    write_f32(this + 0x5C4, field_b4);
    write_f32(this + 0x5D0, field_b4);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_D9D8u32), field_7f4d25f8, global_6, global_4, fadds(f64::from(global_5), f64::from(global_2)), global_3, global);
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    call1(platform::rel(0x80A6_EA20usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_2928u32));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E770` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80a6e770(this: usize) -> u32 {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E870` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a6e870(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6E8C0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_80a6e8c0(this: usize) -> u32 {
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6E9B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6e9b0() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A6EB00` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80a6eb00(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A6EB30` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a6eb30(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A6EB60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a6eb60() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6EB70` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80a6eb70(arg3: u32, arg4: u32) {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6EC00` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a6ec00() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_AB08usize));
    let global_2 = read_u32(platform::rel(0x80B4_AB14usize));
    let global_3 = read_u32(platform::rel(0x80B4_AB0Cusize));
    let global_4 = read_u32(platform::rel(0x80B4_AB10usize));
    let global_5 = read_u32(platform::rel(0x80B4_AB18usize));
    let global_6 = read_u32(platform::rel(0x80B4_AB1Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_AB20usize));
    let global_8 = read_u32(platform::rel(0x80B4_AB24usize));
    let global_9 = read_u32(platform::rel(0x80B4_AB28usize));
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
    method_call(platform::rel(0x80B7_2928u32), platform::rel(0x80B4_AB2Cu32), platform::rel(0x80B4_AB20u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_2928usize), platform::rel(0x80B4_AB48u32));
    write_u32(platform::rel(0x80B7_2934usize), local_20);
    write_u32(platform::rel(0x80B7_2938usize), local_24);
    write_u32(platform::rel(0x80B7_293Cusize), local_28);
    write_u32(platform::rel(0x80B7_2940usize), local_14);
    write_u32(platform::rel(0x80B7_2944usize), local_18);
    write_u32(platform::rel(0x80B7_2948usize), local_1c);
    write_u32(platform::rel(0x80B7_294Cusize), local_8);
    write_u32(platform::rel(0x80B7_2950usize), local_c);
    write_u32(platform::rel(0x80B7_2954usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_2928u32), platform::rel(0x80A6_ED10u32), platform::rel(0x80B7_2918u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6ED70` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a6ed70(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A6EE00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a6ee00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A6F020` (`d_enemiesNP`), 164 bytes.
pub unsafe fn test_state_80a6f020(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_DA6Cusize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let global_2 = read_f32(platform::rel(0x80B2_DA68usize));
    let field_31c = read_f32(this + 0x31C);
    let field_318 = read_f32(this + 0x318);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    let global_3 = read_f32(platform::rel(0x80B2_DA70usize));
    if (fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(field_31c)) as f32))) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global_3)) {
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
/// - Address: `0x80A6F0D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6f0d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6F0E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6f0e0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A6F0F0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80a6f0f0(this: usize) -> f32 {
    let field_714 = u32::from(read_u8(this + 0x714));
    let global = read_f32(platform::rel(0x80B2_DA80usize));
    let field_7f4d2588 = read_f32(((field_714 << 2).wrapping_add(platform::rel(0x80B2_DA78u32))) as usize);
    write_f32(this + 0xE8, field_7f4d2588);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4d2588
}

/// Stores to `+0x84C`.
///
/// # Original (untabled)
/// - Address: `0x80A6F120` (`d_enemiesNP`), 40 bytes.
pub unsafe fn set_84c_80a6f120(this: usize) -> u32 {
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
/// - Address: `0x80A6F150` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800b2ee0_80a6f150(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 4);
    let field_7f4d2578 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_DA88u32))) as usize);
    write_u32(this + 0x6E0, field_7f4d2578);
    result
}

/// Calls `0x80A6EFB0`.
///
/// # Original (untabled)
/// - Address: `0x80A6F1A0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_80a6efb0_80a6f1a0(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A6_EFB0usize), this as u32);
    write_u32(this + 0x85C, result);
    let field_7f4d2568 = read_f32(((result << 2).wrapping_add(platform::rel(0x80B2_DA98u32))) as usize);
    let field_7f4d2560 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_DAA0u32))) as usize);
    write_f32(this + 0xEC, field_7f4d2568);
    write_u32(this + 0x84C, field_7f4d2560);
    result
}
