//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074A040` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074a040(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074A0A0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_8074a0a0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_1438usize));
    let global_2 = read_u32(platform::rel(0x8081_1444usize));
    let global_3 = read_u32(platform::rel(0x8081_143Cusize));
    let global_4 = read_u32(platform::rel(0x8081_1440usize));
    let global_5 = read_u32(platform::rel(0x8081_1448usize));
    let global_6 = read_u32(platform::rel(0x8081_144Cusize));
    let global_7 = read_u32(platform::rel(0x8081_1450usize));
    let global_8 = read_u32(platform::rel(0x8081_1454usize));
    let global_9 = read_u32(platform::rel(0x8081_1458usize));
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
    method_call(platform::rel(0x8083_17D0u32), platform::rel(0x8081_145Cu32), platform::rel(0x8081_1450u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_17D0usize), platform::rel(0x8081_1480u32));
    write_u32(platform::rel(0x8083_17DCusize), local_20);
    write_u32(platform::rel(0x8083_17E0usize), local_24);
    write_u32(platform::rel(0x8083_17E4usize), local_28);
    write_u32(platform::rel(0x8083_17E8usize), local_14);
    write_u32(platform::rel(0x8083_17ECusize), local_18);
    write_u32(platform::rel(0x8083_17F0usize), local_1c);
    write_u32(platform::rel(0x8083_17F4usize), local_8);
    write_u32(platform::rel(0x8083_17F8usize), local_c);
    write_u32(platform::rel(0x8083_17FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_17D0u32), platform::rel(0x8074_A1B0u32), platform::rel(0x8083_17C0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074A210` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074a210(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074A2A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074a2a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074A3A0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8008e890_8074a3a0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global = read_u32(0x8042_9E98);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let field_2c = read_u32(global.wrapping_add(field_120e.wrapping_mul(0x3B0)).wrapping_add(0x2C) as usize);
    let chosen: u32;
    if field_2c != 0 {
        chosen = global.wrapping_add(field_120e.wrapping_mul(0x3B0));
    } else {
        chosen = 0;
    }
    let field_4 = read_u32(this + 4);
    call3(0x8008_E890, chosen, (field_4 >> 12) & 0xF, (this + 0x3D4) as u32);
    write_u32(this + 0x45C, 0);
    write_u32(this + 0x460, 0);
    write_u32(this + 0x464, 0);
    write_u32(this + 0x468, 0);
    write_u32(this + 0x46C, 0);
    write_u32(this + 0x470, 0);
    write_u32(this + 0x474, 0);
    write_u32(this + 0x478, 0);
    write_u32(this + 0x47C, 0);
    write_u32(this + 0x480, 0);
    write_u32(this + 0x484, 0);
    write_u32(this + 0x488, 0);
    write_u32(this + 0x48C, 0);
    write_u32(this + 0x490, 0);
    write_u32(this + 0x494, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_180Cu32));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8074A470` (`d_basesNP`), 76 bytes.
pub unsafe fn call_slot_10_8074a470(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_3d0 = read_u32(this + 0x3D0);
    write_u32(this + 0x3D0, field_3d0.wrapping_add(1));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074A4C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074a4c0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074A4D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074a4d0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074A4E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074a4e0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x8074A5F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3d0_8074a5f0(this: usize) {
    write_u32(this + 0x3D0, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074A890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074a890() {
}

/// Runs 25 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074AD00` (`d_basesNP`), 660 bytes.
pub unsafe fn step_through_80064610_8074ad00(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if (((field_4 >> 8) & 0xF) as i32) <= 0 {
        chosen = 5;
    } else {
        chosen = (field_4 >> 8) & 0xF;
    }
    let field_3d0 = read_u32(this + 0x3D0);
    let chosen_2: u32;
    if (field_3d0 as i32) >= (0x1Eu32 as i32) {
        let field_498 = read_u32(this + 0x498);
        let field_420 = read_u32((((this as u32).wrapping_add(field_498 << 2)).wrapping_add(0x420)) as usize);
        write_u32(stack + 0x20, 0x4330_0000);
        let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E5A0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E5A0usize) + 4)));
        write_u32(stack + 0x24, field_420 ^ 0x8000_0000);
        let global_2 = read_f32(platform::rel(0x807C_E5A8usize));
        let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
        let global_3 = read_f32(platform::rel(0x807C_E5C8usize));
        if field_4 & 0xF == 1 {
            let field_4a0 = read_f32(this + 0x4A0);
            let field_49c = read_f32(this + 0x49C);
            let field_3e4 = read_f32((((this as u32).wrapping_add(field_498 << 2)).wrapping_add(0x3E4)) as usize);
            let global_4 = read_f32(platform::rel(0x807C_E5ACusize));
            write_f32(stack + 0x14, fsubs(f64::from(field_4a0), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(global_2), f64::from(fsubs(local_28, global))))) as f32)));
            write_f32(stack + 0x10, fadds(f64::from(field_49c), f64::from(field_3e4)));
            write_f32(stack + 0x18, global_4);
        } else {
            if field_4 & 0xF == 0 {
                let field_4a0_2 = read_f32(this + 0x4A0);
                let field_49c_2 = read_f32(this + 0x49C);
                let field_3e4_2 = read_f32((((this as u32).wrapping_add(field_498 << 2)).wrapping_add(0x3E4)) as usize);
                let global_5 = read_f32(platform::rel(0x807C_E5ACusize));
                write_f32(stack + 0x14, fsubs(f64::from(field_4a0_2), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(global_2), f64::from(fsubs(local_28, global))))) as f32)));
                write_f32(stack + 0x10, fsubs(f64::from(field_49c_2), f64::from(field_3e4_2)));
                write_f32(stack + 0x18, global_5);
            } else {
                if field_4 & 0xF == 2 {
                    let field_49c_3 = read_f32(this + 0x49C);
                    let field_4a0_3 = read_f32(this + 0x4A0);
                    let field_3e4_3 = read_f32((((this as u32).wrapping_add(field_498 << 2)).wrapping_add(0x3E4)) as usize);
                    let global_6 = read_f32(platform::rel(0x807C_E5ACusize));
                    write_f32(stack + 0x10, fadds(f64::from(field_49c_3), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(global_2), f64::from(fsubs(local_28, global))))) as f32)));
                    write_f32(stack + 0x14, fsubs(f64::from(field_4a0_3), f64::from(field_3e4_3)));
                    write_f32(stack + 0x18, global_6);
                } else {
                    if field_4 & 0xF == 3 {
                        let field_49c_4 = read_f32(this + 0x49C);
                        let field_4a0_4 = read_f32(this + 0x4A0);
                        let field_3e4_4 = read_f32((((this as u32).wrapping_add(field_498 << 2)).wrapping_add(0x3E4)) as usize);
                        let global_7 = read_f32(platform::rel(0x807C_E5ACusize));
                        write_f32(stack + 0x10, fadds(f64::from(field_49c_4), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(global_2), f64::from(fsubs(local_28, global))))) as f32)));
                        write_f32(stack + 0x14, fadds(f64::from(field_4a0_4), f64::from(field_3e4_4)));
                        write_f32(stack + 0x18, global_7);
                    }
                }
            }
        }
        let local_18 = read_f32(stack + 0x10);
        let pointer = read_u32(0x8042_9E00) as usize;
        let field_38 = read_f32(pointer + 0x38);
        let field_3c = read_f32(pointer + 0x3C);
        let field_44 = read_f32(pointer + 0x44);
        let field_40 = read_f32(pointer + 0x40);
        write_f32(stack + 8, field_38);
        write_f32(stack + 0xC, field_3c);
        write_f32(stack, field_40);
        write_f32(stack + 4, field_44);
        let chosen_3: u32;
        if local_18 > field_38 {
            if !(local_18 < fadds(f64::from(field_38), f64::from(field_40))) {
                let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result = method_call(0x105, 0x30, (stack + 0x10) as u32, 0, 0, platform::rel(0x807C_E5B0u32), field_4 & 0xF, local_18, field_3c, field_44, field_40);
                let field_498_2 = read_u32(this + 0x498);
                let field_0 = read_u32(result as usize);
                write_u32((((this as u32).wrapping_add(field_498_2 << 2)).wrapping_add(0x45C)) as usize, field_0);
                let field_4_2 = read_u32(this + 4);
                if field_4_2 & 0xF == 1 {
                    call3(platform::rel(0x806B_AEB0usize), result, 0xFFFF_8000, field_0);
                } else {
                    if field_4_2 & 0xF == 0 {
                        call3(platform::rel(0x806B_AEB0usize), result, 0, field_0);
                    } else {
                        if field_4_2 & 0xF == 2 {
                            call3(platform::rel(0x806B_AEB0usize), result, 0x4000, field_0);
                        } else {
                            if field_4_2 & 0xF == 3 {
                                call3(platform::rel(0x806B_AEB0usize), result, 0xFFFF_C000, field_0);
                            }
                        }
                    }
                }
                let field_498_3 = read_u32(this + 0x498);
                write_u32(this + 0x3D0, 0);
                write_u32(this + 0x498, field_498_3.wrapping_add(1));
                let chosen_4: u32;
                if (field_498_3.wrapping_add(1) as i32) >= (chosen as i32) {
                    let object_394 = read_u32(this + 0x394) as usize;
                    let method = read_u32(object_394 + 0x18) as usize;
                    let result_6 = call2(method, (this + 0x394) as u32, platform::rel(0x8083_180Cu32));
                    chosen_4 = result_6;
                } else {
                    chosen_4 = field_498_3;
                }
                return chosen_4;
            }
            let local_1c = read_f32(stack + 0x14);
            if !(local_1c < field_3c) {
                let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_7 = method_call(0x105, 0x30, (stack + 0x10) as u32, 0, 0, platform::rel(0x807C_E5B0u32), field_4 & 0xF, local_1c, field_3c, field_44, field_40);
                let field_498_4 = read_u32(this + 0x498);
                let field_0_2 = read_u32(result_7 as usize);
                write_u32((((this as u32).wrapping_add(field_498_4 << 2)).wrapping_add(0x45C)) as usize, field_0_2);
                let field_4_3 = read_u32(this + 4);
                if field_4_3 & 0xF == 1 {
                    call3(platform::rel(0x806B_AEB0usize), result_7, 0xFFFF_8000, field_0_2);
                } else {
                    if field_4_3 & 0xF == 0 {
                        call3(platform::rel(0x806B_AEB0usize), result_7, 0, field_0_2);
                    } else {
                        if field_4_3 & 0xF == 2 {
                            call3(platform::rel(0x806B_AEB0usize), result_7, 0x4000, field_0_2);
                        } else {
                            if field_4_3 & 0xF == 3 {
                                call3(platform::rel(0x806B_AEB0usize), result_7, 0xFFFF_C000, field_0_2);
                            }
                        }
                    }
                }
                let field_498_5 = read_u32(this + 0x498);
                write_u32(this + 0x3D0, 0);
                write_u32(this + 0x498, field_498_5.wrapping_add(1));
                let chosen_5: u32;
                if (field_498_5.wrapping_add(1) as i32) >= (chosen as i32) {
                    let object_394_2 = read_u32(this + 0x394) as usize;
                    let method_3 = read_u32(object_394_2 + 0x18) as usize;
                    let result_12 = call2(method_3, (this + 0x394) as u32, platform::rel(0x8083_180Cu32));
                    chosen_5 = result_12;
                } else {
                    chosen_5 = field_498_5;
                }
                return chosen_5;
            }
            if !(local_1c > fsubs(f64::from(field_3c), f64::from(field_44))) {
                let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_13 = method_call(0x105, 0x30, (stack + 0x10) as u32, 0, 0, platform::rel(0x807C_E5B0u32), field_4 & 0xF, local_1c, field_3c, field_44, field_40);
                let field_498_6 = read_u32(this + 0x498);
                let field_0_3 = read_u32(result_13 as usize);
                write_u32((((this as u32).wrapping_add(field_498_6 << 2)).wrapping_add(0x45C)) as usize, field_0_3);
                let field_4_4 = read_u32(this + 4);
                if field_4_4 & 0xF == 1 {
                    call3(platform::rel(0x806B_AEB0usize), result_13, 0xFFFF_8000, field_0_3);
                } else {
                    if field_4_4 & 0xF == 0 {
                        call3(platform::rel(0x806B_AEB0usize), result_13, 0, field_0_3);
                    } else {
                        if field_4_4 & 0xF == 2 {
                            call3(platform::rel(0x806B_AEB0usize), result_13, 0x4000, field_0_3);
                        } else {
                            if field_4_4 & 0xF == 3 {
                                call3(platform::rel(0x806B_AEB0usize), result_13, 0xFFFF_C000, field_0_3);
                            }
                        }
                    }
                }
                let field_498_7 = read_u32(this + 0x498);
                write_u32(this + 0x3D0, 0);
                write_u32(this + 0x498, field_498_7.wrapping_add(1));
                let chosen_6: u32;
                if (field_498_7.wrapping_add(1) as i32) >= (chosen as i32) {
                    let object_394_3 = read_u32(this + 0x394) as usize;
                    let method_4 = read_u32(object_394_3 + 0x18) as usize;
                    let result_18 = call2(method_4, (this + 0x394) as u32, platform::rel(0x8083_180Cu32));
                    chosen_6 = result_18;
                } else {
                    chosen_6 = field_498_7;
                }
                return chosen_6;
            }
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_4 + 0x18) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_19 = method_call((this + 0x394) as u32, platform::rel(0x8083_180Cu32), platform::rel(0x807D_0000u32), field_420, (this as u32).wrapping_add(field_498 << 2), platform::rel(0x807C_E5B0u32), field_4 & 0xF, local_1c, field_3c, field_44, field_40);
            chosen_3 = result_19;
        } else {
            let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_20 = method_call(0x105, 0x30, (stack + 0x10) as u32, 0, 0, platform::rel(0x807C_E5B0u32), field_4 & 0xF, local_18, field_3c, field_44, field_40);
            let field_498_8 = read_u32(this + 0x498);
            let field_0_4 = read_u32(result_20 as usize);
            write_u32((((this as u32).wrapping_add(field_498_8 << 2)).wrapping_add(0x45C)) as usize, field_0_4);
            let field_4_5 = read_u32(this + 4);
            if field_4_5 & 0xF == 1 {
                call3(platform::rel(0x806B_AEB0usize), result_20, 0xFFFF_8000, field_0_4);
            } else {
                if field_4_5 & 0xF == 0 {
                    call3(platform::rel(0x806B_AEB0usize), result_20, 0, field_0_4);
                } else {
                    if field_4_5 & 0xF == 2 {
                        call3(platform::rel(0x806B_AEB0usize), result_20, 0x4000, field_0_4);
                    } else {
                        if field_4_5 & 0xF == 3 {
                            call3(platform::rel(0x806B_AEB0usize), result_20, 0xFFFF_C000, field_0_4);
                        }
                    }
                }
            }
            let field_498_9 = read_u32(this + 0x498);
            write_u32(this + 0x3D0, 0);
            write_u32(this + 0x498, field_498_9.wrapping_add(1));
            let chosen_7: u32;
            if (field_498_9.wrapping_add(1) as i32) >= (chosen as i32) {
                let object_394_5 = read_u32(this + 0x394) as usize;
                let method_5 = read_u32(object_394_5 + 0x18) as usize;
                let result_25 = call2(method_5, (this + 0x394) as u32, platform::rel(0x8083_180Cu32));
                chosen_7 = result_25;
            } else {
                chosen_7 = field_498_9;
            }
            chosen_3 = chosen_7;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = this as u32;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074AFA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074afa0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074AFB0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074afb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074B010` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_8074a380_8074b010() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_15C0usize));
    let global_2 = read_u32(platform::rel(0x8081_15C4usize));
    let global_3 = read_u32(platform::rel(0x8081_15C8usize));
    let global_4 = read_u32(platform::rel(0x8081_15CCusize));
    let global_5 = read_u32(platform::rel(0x8081_15D0usize));
    let global_6 = read_u32(platform::rel(0x8081_15D4usize));
    let global_7 = read_u32(platform::rel(0x8081_15D8usize));
    let global_8 = read_u32(platform::rel(0x8081_15DCusize));
    let global_9 = read_u32(platform::rel(0x8081_15E0usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8074_A380usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8081_15D8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8083_180Cu32), platform::rel(0x8081_1608u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1818usize), local_44);
    write_u32(platform::rel(0x8083_181Cusize), local_48);
    write_u32(platform::rel(0x8083_1820usize), local_4c);
    write_u32(platform::rel(0x8083_1824usize), local_38);
    write_u32(platform::rel(0x8083_1828usize), local_3c);
    write_u32(platform::rel(0x8083_182Cusize), local_40);
    write_u32(platform::rel(0x8083_1830usize), local_2c);
    write_u32(platform::rel(0x8083_1834usize), local_30);
    write_u32(platform::rel(0x8083_1838usize), local_34);
    write_u32(platform::rel(0x8083_180Cusize), platform::rel(0x8081_1648u32));
    write_u32(platform::rel(0x8083_183Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_180Cu32), platform::rel(0x8074_B250u32), platform::rel(0x8083_1800u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8081_15E4usize));
    let global_11 = read_u32(platform::rel(0x8081_15E8usize));
    let global_12 = read_u32(platform::rel(0x8081_15ECusize));
    let global_13 = read_u32(platform::rel(0x8081_15F0usize));
    let global_14 = read_u32(platform::rel(0x8081_15F4usize));
    let global_15 = read_u32(platform::rel(0x8081_15F8usize));
    let global_16 = read_u32(platform::rel(0x8081_15FCusize));
    let global_17 = read_u32(platform::rel(0x8081_1600usize));
    let global_18 = read_u32(platform::rel(0x8081_1604usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8074_A390usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8081_15FCu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8083_184Cu32), platform::rel(0x8081_1628u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1858usize), local_20);
    write_u32(platform::rel(0x8083_185Cusize), local_24);
    write_u32(platform::rel(0x8083_1860usize), local_28);
    write_u32(platform::rel(0x8083_1864usize), local_14);
    write_u32(platform::rel(0x8083_1868usize), local_18);
    write_u32(platform::rel(0x8083_186Cusize), local_1c);
    write_u32(platform::rel(0x8083_1870usize), local_8);
    write_u32(platform::rel(0x8083_1874usize), local_c);
    write_u32(platform::rel(0x8083_1878usize), local_10);
    write_u32(platform::rel(0x8083_184Cusize), platform::rel(0x8081_1648u32));
    write_u32(platform::rel(0x8083_187Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_184Cu32), platform::rel(0x8074_B250u32), platform::rel(0x8083_1840u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074B2B0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8074b390_8074b2b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8074_B390usize), field_30);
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
/// - Address: `0x8074B500` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074b500(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8074B5E0` (`d_basesNP`), 76 bytes.
pub unsafe fn call_slot_18_8074b5e0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D0, field_4 & 0xF);
    write_u32(this + 0x3E0, (field_4 >> 4) & 3);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call3(method, (this + 0x394) as u32, platform::rel(0x8083_1890u32), field_4 & 0xF);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074B630` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_8074b770_8074b630(this: usize) -> u32 {
    let result = call1(platform::rel(0x8074_B770usize), this as u32);
    if result != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8083_1890u32));
        if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x10) as usize;
            call1(method_3, (this + 0x394) as u32);
            return 1;
        }
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_5 = read_u32(object_394_3 + 0x18) as usize;
        call2(method_5, (this + 0x394) as u32, platform::rel(0x8083_18D0u32));
    } else {
        let object_394_4 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_4 + 0x28) as usize;
        let result_6 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_6 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_7 = call2(method_6, result_6, platform::rel(0x8083_1890u32));
        if (0u32.wrapping_sub(result_7) | result_7) >> 31 == 0 {
            let object_394_5 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_5 + 0x18) as usize;
            call2(method_7, (this + 0x394) as u32, platform::rel(0x8083_1890u32));
        }
    }
    let object_394_6 = read_u32(this + 0x394) as usize;
    let method_8 = read_u32(object_394_6 + 0x10) as usize;
    call1(method_8, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074B740` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074b740() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074B750` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074b750() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074B760` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074b760() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074BA90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074ba90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074BAA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074baa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074BAB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074bab0() {
}

/// Stores 5 fields, starting at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x8074BAC0` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_3d4_8074bac0(this: usize) {
    let global = read_f32(platform::rel(0x807C_E614usize));
    write_u32(this + 0x3D4, 3);
    write_u32(this + 0x3D8, 0);
    write_f32(this + 0x3E4, global);
    write_f32(this + 0x3E8, global);
    write_f32(this + 0x3EC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074BAF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074baf0() {
}

/// Writes fixed values, starting at `+0x3DC`.
///
/// # Original (untabled)
/// - Address: `0x8074BC00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3dc_8074bc00(this: usize) {
    write_u32(this + 0x3DC, 0x168);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074BC10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074bc10() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8074BC20` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_8074bc20(this: usize) -> u32 {
    let field_3dc = read_u32(this + 0x3DC);
    write_u32(this + 0x3DC, field_3dc.wrapping_sub(1));
    if (field_3dc.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_18D0u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074BC50` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074bc50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074BCB0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_8074bcb0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_17A0usize));
    let global_2 = read_u32(platform::rel(0x8081_17A4usize));
    let global_3 = read_u32(platform::rel(0x8081_17A8usize));
    let global_4 = read_u32(platform::rel(0x8081_17ACusize));
    let global_5 = read_u32(platform::rel(0x8081_17B0usize));
    let global_6 = read_u32(platform::rel(0x8081_17B4usize));
    let global_7 = read_u32(platform::rel(0x8081_17B8usize));
    let global_8 = read_u32(platform::rel(0x8081_17BCusize));
    let global_9 = read_u32(platform::rel(0x8081_17C0usize));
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
    method_call(platform::rel(0x8083_1890u32), platform::rel(0x8081_180Cu32), platform::rel(0x8081_17B8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_1890usize), platform::rel(0x8081_186Cu32));
    write_u32(platform::rel(0x8083_189Cusize), local_68);
    write_u32(platform::rel(0x8083_18A0usize), local_6c);
    write_u32(platform::rel(0x8083_18A4usize), local_70);
    write_u32(platform::rel(0x8083_18A8usize), local_5c);
    write_u32(platform::rel(0x8083_18ACusize), local_60);
    write_u32(platform::rel(0x8083_18B0usize), local_64);
    write_u32(platform::rel(0x8083_18B4usize), local_50);
    write_u32(platform::rel(0x8083_18B8usize), local_54);
    write_u32(platform::rel(0x8083_18BCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1890u32), platform::rel(0x8074_BF30u32), platform::rel(0x8083_1880u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8081_17C4usize));
    let global_11 = read_u32(platform::rel(0x8081_17C8usize));
    let global_12 = read_u32(platform::rel(0x8081_17CCusize));
    let global_13 = read_u32(platform::rel(0x8081_17D0usize));
    let global_14 = read_u32(platform::rel(0x8081_17D4usize));
    let global_15 = read_u32(platform::rel(0x8081_17D8usize));
    let global_16 = read_u32(platform::rel(0x8081_17DCusize));
    let global_17 = read_u32(platform::rel(0x8081_17E0usize));
    let global_18 = read_u32(platform::rel(0x8081_17E4usize));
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
    method_call(platform::rel(0x8083_18D0u32), platform::rel(0x8081_182Cu32), platform::rel(0x8081_17DCu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_18D0usize), platform::rel(0x8081_186Cu32));
    write_u32(platform::rel(0x8083_18DCusize), local_44);
    write_u32(platform::rel(0x8083_18E0usize), local_48);
    write_u32(platform::rel(0x8083_18E4usize), local_4c);
    write_u32(platform::rel(0x8083_18E8usize), local_38);
    write_u32(platform::rel(0x8083_18ECusize), local_3c);
    write_u32(platform::rel(0x8083_18F0usize), local_40);
    write_u32(platform::rel(0x8083_18F4usize), local_2c);
    write_u32(platform::rel(0x8083_18F8usize), local_30);
    write_u32(platform::rel(0x8083_18FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_18D0u32), platform::rel(0x8074_BF30u32), platform::rel(0x8083_18C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8081_17E8usize));
    let global_20 = read_u32(platform::rel(0x8081_17ECusize));
    let global_21 = read_u32(platform::rel(0x8081_17F0usize));
    let global_22 = read_u32(platform::rel(0x8081_17F4usize));
    let global_23 = read_u32(platform::rel(0x8081_17F8usize));
    let global_24 = read_u32(platform::rel(0x8081_17FCusize));
    let global_25 = read_u32(platform::rel(0x8081_1800usize));
    let global_26 = read_u32(platform::rel(0x8081_1804usize));
    let global_27 = read_u32(platform::rel(0x8081_1808usize));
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
    method_call(platform::rel(0x8083_1910u32), platform::rel(0x8081_184Cu32), platform::rel(0x8081_1800u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1910usize), platform::rel(0x8081_186Cu32));
    write_u32(platform::rel(0x8083_191Cusize), local_20);
    write_u32(platform::rel(0x8083_1920usize), local_24);
    write_u32(platform::rel(0x8083_1924usize), local_28);
    write_u32(platform::rel(0x8083_1928usize), local_14);
    write_u32(platform::rel(0x8083_192Cusize), local_18);
    write_u32(platform::rel(0x8083_1930usize), local_1c);
    write_u32(platform::rel(0x8083_1934usize), global_19);
    write_u32(platform::rel(0x8083_1938usize), local_c);
    write_u32(platform::rel(0x8083_193Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_1910u32), platform::rel(0x8074_BF30u32), platform::rel(0x8083_1900u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074BF90` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074bf90(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074C020` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074c020(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074C100` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_virtual_8074c100(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x418, 0xFF);
    let field_7f8319e0 = u32::from(read_u8((((field_4 >> 4) & 0xF).wrapping_add(platform::rel(0x807C_E620u32))) as usize));
    write_u8(this + 0x430, (field_4 & 0xF) as u8);
    write_u8(this + 0x431, field_7f8319e0 as u8);
    write_u8(this + 0x432, ((field_4 >> 8) & 0xF) as u8);
    write_u8(this + 0x433, ((field_4 >> 12) & 0xFF) as u8);
    write_u32(this + 0x3D0, 0);
    write_u32(this + 0x3D4, 0);
    if (field_4 >> 8) & 0xF == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call7(method_2, (this + 0x394) as u32, platform::rel(0x8083_1950u32), (field_4 >> 12) & 0xFF, (field_4 >> 8) & 0xF, field_7f8319e0, field_4 & 0xF, field_4);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        call7(method, (this + 0x394) as u32, platform::rel(0x8083_1990u32), (field_4 >> 12) & 0xFF, (field_4 >> 8) & 0xF, field_7f8319e0, field_4 & 0xF, field_4);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074C1A0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_8074c1f0_8074c1a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8074_C1F0usize), this as u32);
    1
}

/// Writes fixed values, starting at `+0x42A`.
///
/// # Original (untabled)
/// - Address: `0x8074CA40` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_42a_8074ca40(this: usize) {
    write_u16(this + 0x42A, 8);
    write_u32(this + 0x41C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074CA60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074ca60() {
}

/// Stores 7 fields, starting at `+0x42A`.
///
/// # Original (untabled)
/// - Address: `0x8074CB60` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_42a_8074cb60(this: usize) {
    let global = read_f32(platform::rel(0x807C_E624usize));
    write_u16(this + 0x42A, 8);
    write_u16(this + 0x42E, 0);
    write_f32(this + 0x408, global);
    write_f32(this + 0x40C, global);
    write_f32(this + 0x410, global);
    write_f32(this + 0x414, global);
    write_u32(this + 0x41C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074CB90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074cb90() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074CE20` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074ce20(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074CE80` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8074ce80() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_1990usize));
    let global_2 = read_u32(platform::rel(0x8081_1994usize));
    let global_3 = read_u32(platform::rel(0x8081_1998usize));
    let global_4 = read_u32(platform::rel(0x8081_199Cusize));
    let global_5 = read_u32(platform::rel(0x8081_19A0usize));
    let global_6 = read_u32(platform::rel(0x8081_19A4usize));
    let global_7 = read_u32(platform::rel(0x8081_19A8usize));
    let global_8 = read_u32(platform::rel(0x8081_19ACusize));
    let global_9 = read_u32(platform::rel(0x8081_19B0usize));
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
    method_call(platform::rel(0x8083_1950u32), platform::rel(0x8081_19D8u32), platform::rel(0x8081_19A8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1950usize), platform::rel(0x8081_1A28u32));
    write_u32(platform::rel(0x8083_195Cusize), local_44);
    write_u32(platform::rel(0x8083_1960usize), local_48);
    write_u32(platform::rel(0x8083_1964usize), local_4c);
    write_u32(platform::rel(0x8083_1968usize), local_38);
    write_u32(platform::rel(0x8083_196Cusize), local_3c);
    write_u32(platform::rel(0x8083_1970usize), local_40);
    write_u32(platform::rel(0x8083_1974usize), local_2c);
    write_u32(platform::rel(0x8083_1978usize), local_30);
    write_u32(platform::rel(0x8083_197Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1950u32), platform::rel(0x8074_D040u32), platform::rel(0x8083_1940u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8081_19B4usize));
    let global_11 = read_u32(platform::rel(0x8081_19B8usize));
    let global_12 = read_u32(platform::rel(0x8081_19BCusize));
    let global_13 = read_u32(platform::rel(0x8081_19C0usize));
    let global_14 = read_u32(platform::rel(0x8081_19C4usize));
    let global_15 = read_u32(platform::rel(0x8081_19C8usize));
    let global_16 = read_u32(platform::rel(0x8081_19CCusize));
    let global_17 = read_u32(platform::rel(0x8081_19D0usize));
    let global_18 = read_u32(platform::rel(0x8081_19D4usize));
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
    method_call(platform::rel(0x8083_1990u32), platform::rel(0x8081_1A00u32), platform::rel(0x8081_19CCu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1990usize), platform::rel(0x8081_1A28u32));
    write_u32(platform::rel(0x8083_199Cusize), local_20);
    write_u32(platform::rel(0x8083_19A0usize), local_24);
    write_u32(platform::rel(0x8083_19A4usize), local_28);
    write_u32(platform::rel(0x8083_19A8usize), local_14);
    write_u32(platform::rel(0x8083_19ACusize), local_18);
    write_u32(platform::rel(0x8083_19B0usize), local_1c);
    write_u32(platform::rel(0x8083_19B4usize), global_10);
    write_u32(platform::rel(0x8083_19B8usize), local_c);
    write_u32(platform::rel(0x8083_19BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8083_1990u32), platform::rel(0x8074_D040u32), platform::rel(0x8083_1980u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D0A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074d0a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074D130` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074d130(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8074D210` (`d_basesNP`), 72 bytes.
pub unsafe fn call_slot_18_8074d210(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D4, (field_4 >> 24).wrapping_mul(0x14));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_19D0u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D260` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_8074d260(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074D2B0` (`d_basesNP`), 244 bytes.
pub unsafe fn return_1_8074d2b0() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D2C0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_800a7740_8074d2c0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 != 0 {
        write_u32(this + 0x3D0, field_3d0.wrapping_sub(1));
    }
    let field_3d0_2 = read_u32(this + 0x3D0);
    let chosen: u32;
    if field_3d0_2 == 0 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 8, field_ac);
        let global = read_u32(0x8042_9F10);
        write_f32(stack + 0xC, field_b0);
        write_f32(stack + 0x10, field_b4);
        let method_call = platform::guest_fn!(0x800A_7740, fn(u32, f32, f32) -> f32);
        let result = method_call(global, field_b0, field_ac);
        write_f32(stack + 0x10, result);
        let field_3d4 = read_u32(this + 0x3D4);
        write_u32(this + 0x3D0, field_3d4);
        let result_2 = call2(platform::rel(0x80AA_A480usize), (stack + 8) as u32, 1);
        let chosen_2: u32;
        if result_2 != 0 {
            let global_2 = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            let result_4 = call4(0x8019_8C30, global_2, 0x1C5, stack as u32, 0);
            chosen_2 = result_4;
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
/// - Address: `0x8074D380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074d380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074D390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074d390() {
}

/// Calls `0x8074D2C0`.
///
/// # Original (untabled)
/// - Address: `0x8074D3A0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8074d2c0_8074d3a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8074_D2C0usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D3B0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074d3b0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074D410` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_8074d410() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_1B50usize));
    let global_2 = read_u32(platform::rel(0x8081_1B5Cusize));
    let global_3 = read_u32(platform::rel(0x8081_1B54usize));
    let global_4 = read_u32(platform::rel(0x8081_1B58usize));
    let global_5 = read_u32(platform::rel(0x8081_1B60usize));
    let global_6 = read_u32(platform::rel(0x8081_1B64usize));
    let global_7 = read_u32(platform::rel(0x8081_1B68usize));
    let global_8 = read_u32(platform::rel(0x8081_1B6Cusize));
    let global_9 = read_u32(platform::rel(0x8081_1B70usize));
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
    method_call(platform::rel(0x8083_19D0u32), platform::rel(0x8081_1B74u32), platform::rel(0x8081_1B68u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_19D0usize), platform::rel(0x8081_1B9Cu32));
    write_u32(platform::rel(0x8083_19DCusize), local_20);
    write_u32(platform::rel(0x8083_19E0usize), local_24);
    write_u32(platform::rel(0x8083_19E4usize), local_28);
    write_u32(platform::rel(0x8083_19E8usize), local_14);
    write_u32(platform::rel(0x8083_19ECusize), local_18);
    write_u32(platform::rel(0x8083_19F0usize), local_1c);
    write_u32(platform::rel(0x8083_19F4usize), local_8);
    write_u32(platform::rel(0x8083_19F8usize), local_c);
    write_u32(platform::rel(0x8083_19FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_19D0u32), platform::rel(0x8074_D520u32), platform::rel(0x8083_19C0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D580` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074d580(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074D610` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074d610(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D770` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_80064f50_8074d770(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_3a4 = u32::from(read_u8(this + 0x3A4));
        write_u8(this + 0x3A4, field_3a4.wrapping_sub(1) as u8);
        if field_3a4.wrapping_sub(1) & 0xFF == 0 {
            let field_3a0 = read_u32(this + 0x3A0);
            call5(0x8006_4610, 0xC6, field_3a0, (this + 0x394) as u32, 0, 0);
            write_u8(this + 0x3A4, 0xB4);
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D7F0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8074d7f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074D850` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8074d850() -> u32 {
    let result = call1(0x8016_28C0, 0x3E0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_1CD8u32));
    }
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8074D8A0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_8074d8a0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x3DC, ((field_4 >> 12) & 0xFF) as u8);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1A18u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074D8F0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_8074d940_8074d8f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8074_D940usize), this as u32);
    1
}

/// Writes fixed values, starting at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x8074DD10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3d4_8074dd10(this: usize) {
    write_u32(this + 0x3D4, 8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074DD20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074dd20() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074DE30` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8074de30(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074DE90` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_8074de90() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_1DB8usize));
    let global_2 = read_u32(platform::rel(0x8081_1DC4usize));
    let global_3 = read_u32(platform::rel(0x8081_1DBCusize));
    let global_4 = read_u32(platform::rel(0x8081_1DC0usize));
    let global_5 = read_u32(platform::rel(0x8081_1DC8usize));
    let global_6 = read_u32(platform::rel(0x8081_1DCCusize));
    let global_7 = read_u32(platform::rel(0x8081_1DD0usize));
    let global_8 = read_u32(platform::rel(0x8081_1DD4usize));
    let global_9 = read_u32(platform::rel(0x8081_1DD8usize));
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
    method_call(platform::rel(0x8083_1A18u32), platform::rel(0x8081_1DDCu32), platform::rel(0x8081_1DD0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1A18usize), platform::rel(0x8081_1E04u32));
    write_u32(platform::rel(0x8083_1A24usize), local_20);
    write_u32(platform::rel(0x8083_1A28usize), local_24);
    write_u32(platform::rel(0x8083_1A2Cusize), local_28);
    write_u32(platform::rel(0x8083_1A30usize), local_14);
    write_u32(platform::rel(0x8083_1A34usize), local_18);
    write_u32(platform::rel(0x8083_1A38usize), local_1c);
    write_u32(platform::rel(0x8083_1A3Cusize), local_8);
    write_u32(platform::rel(0x8083_1A40usize), local_c);
    write_u32(platform::rel(0x8083_1A44usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_1A18u32), platform::rel(0x8074_DFA0u32), platform::rel(0x8083_1A08u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074E000` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074e000(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074E090` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074e090(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 11 fields, starting at `+0x320`.
///
/// # Original (untabled)
/// - Address: `0x8074E180` (`d_basesNP`), 136 bytes.
pub unsafe fn copy_into_320_8074e180(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let global = read_f32(0x8042_BB08);
    let global_2 = read_f32(platform::rel(0x807C_E698usize));
    let global_3 = read_f32(0x8042_BB0C);
    let global_4 = read_f32(platform::rel(0x807C_E690usize));
    let global_5 = read_f32(platform::rel(0x807C_E694usize));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_5);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, fadds(f64::from(global_2), f64::from(global)));
    write_f32(stack + 0xC, fadds(f64::from(global_2), f64::from(global)));
    write_f32(this + 0x338, global_3);
    write_f32(this + 0x33C, global_3);
    write_f32(this + 0x340, fadds(f64::from(global_2), f64::from(global)));
    write_f32(this + 0x344, fadds(f64::from(global_2), f64::from(global)));
    write_u32(this + 0x39C, (field_4 >> 28) & 1);
    write_u32(this + 0x398, (field_4 >> 8) & 0xF);
    if (field_4 >> 8) & 0xF == 0 {
        write_u32(this + 0x398, 3);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074E210` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8074e280_8074e210(arg3: u32) -> u32 {
    call1(platform::rel(0x8074_E280usize), arg3);
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074E250` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074e250() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074E260` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074e260() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074E270` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074e270() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074E590` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8074e590(arg3: u32, arg4: u32) {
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
/// - Address: `0x8074E5F0` (`d_basesNP`), 108 bytes.
pub unsafe fn create_8074e5f0() -> u32 {
    let result = call1(0x8016_28C0, 0x520);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_1F58u32));
        call2(0x8006_9020, result.wrapping_add(0x3D4), platform::rel(0x8081_1F58u32));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F4));
        call1(0x8007_F7A0, result.wrapping_add(0x434));
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074E660` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_80068ce0_8074e660(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D48);
    let method_call = platform::guest_fn!(0x8006_8CE0, fn(u32) -> f32);
    let result = method_call(global);
    write_f32(this + 0x518, result);
    call1(platform::rel(0x8074_E8D0usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_E6B4usize));
    write_f32(stack, global_2);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_2);
    let field_38f = u32::from(read_u8(this + 0x38F));
    call6(0x8007_FB10, (this + 0x434) as u32, this as u32, platform::rel(0x8083_1A88u32), 3, field_38f, stack as u32);
    write_u8(this + 0x511, 3);
    call1(0x8007_F900, (this + 0x434) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1A58u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074E710` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8074e7d0_8074e710(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8074_E7D0usize), this as u32);
    call1(0x8007_FDA0, (this + 0x434) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8074E770` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8074e770(this: usize) -> u32 {
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method = read_u32(object_3f4 + 0x14) as usize;
    call1(method, (this + 0x3F4) as u32);
    1
}

/// Writes fixed values, starting at `+0x51C`.
///
/// # Original (untabled)
/// - Address: `0x8074E9F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_51c_8074e9f0(this: usize) {
    write_u16(this + 0x51C, 0x3C);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074EA00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074ea00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074EA70` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_8074ea70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x434), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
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
/// - Address: `0x8074EC90` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8074ec90(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8074ED20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8074ed20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x8074EE00` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_8074ee00(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074EE30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074ee30() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074EE40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074ee40() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074EE50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074ee50() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8074EE60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8074ee60() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074EE70` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80095130_8074ee70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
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
/// - Address: `0x8074EED0` (`d_basesNP`), 216 bytes.
pub unsafe fn create_8074eed0() -> u32 {
    let result = call1(0x8016_28C0, 0x6A8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_23E0u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8081_23E0u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_8D10, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x430) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x468) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x46C) as usize, 0);
        write_u32(result.wrapping_add(0x470) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x474), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x468) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x490) as usize, 0);
        write_u32(result.wrapping_add(0x494) as usize, platform::rel(0x8081_24C0u32));
        write_u32(result.wrapping_add(0x498) as usize, result);
        call2(0x8007_F7A0, result.wrapping_add(0x49C), platform::rel(0x8081_24C0u32));
        call1(0x8007_F7A0, result.wrapping_add(0x580));
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8074EFB0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8074efb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074F790` (`d_basesNP`), 452 bytes.
pub unsafe fn step_through_8074f3c0_8074f790(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E700usize));
    let global_2 = read_f32(platform::rel(0x807C_E6C8usize));
    let global_3 = read_f32(platform::rel(0x807C_E710usize));
    let global_4 = read_f32(platform::rel(0x807C_E714usize));
    let global_5 = read_f32(platform::rel(0x807C_E718usize));
    let global_6 = read_f32(platform::rel(0x807C_E71Cusize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_5);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_6);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x8074_F3C0usize), fn(u32, f32, f32, f32, f32, f32) -> f32);
    let result = method_call(this as u32, global_5, global_4, global_3, global_2, global);
    write_u32(stack + 4, (field_4 & 3) ^ 0x8000_0000);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E750usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E750usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let method_call = platform::guest_fn!(platform::rel(0x8074_F1A0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, result, fsubs(local_8, global_7));
    let field_ac = read_f32(this + 0xAC);
    let global_8 = read_f32(platform::rel(0x807C_E724usize));
    let global_9 = read_f32(platform::rel(0x807C_E72Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let global_10 = read_f32(platform::rel(0x807C_E728usize));
    let global_11 = read_f32(platform::rel(0x807C_E6C8usize));
    let field_b4 = read_f32(this + 0xB4);
    let global_12 = read_f32(platform::rel(0x807C_E730usize));
    let global_13 = read_f32(platform::rel(0x807C_E720usize));
    let global_14 = read_f32(platform::rel(0x807C_E734usize));
    write_f32(this + 0x678, global_11);
    let global_15 = read_f32(platform::rel(0x807C_E738usize));
    write_f32(this + 0x67C, global_13);
    let global_16 = read_f32(platform::rel(0x807C_E73Cusize));
    write_f32(this + 0x680, global_11);
    write_f32(this + 0x68C, field_b4);
    write_f32(this + 0x684, fadds(f64::from(field_ac), f64::from(global_8)));
    write_f32(this + 0x688, fadds(f64::from(field_b0), f64::from(global_10)));
    write_f32(this + 0x698, field_b4);
    write_f32(this + 0x690, fadds(f64::from(field_ac), f64::from(global_9)));
    write_f32(this + 0x694, fadds(f64::from(field_b0), f64::from(global_12)));
    write_f32(this + 0x69C, global_14);
    write_u16(this + 0x6A0, 0xC000);
    write_u16(this + 0x6A2, 0);
    write_u8(this + 0x6A4, 0);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x49C) as u32, this as u32, platform::rel(0x8074_F0D0u32), 0, 0, 3, 0, 0, global_15, global_13, global_16, global_11, fadds(f64::from(field_b0), f64::from(global_12)), fadds(f64::from(field_ac), f64::from(global_9)), fadds(f64::from(field_b0), f64::from(global_10)), fadds(f64::from(field_ac), f64::from(global_8)));
    call1(0x8007_F900, (this + 0x49C) as u32);
    let global_17 = read_f32(platform::rel(0x807C_E740usize));
    let global_18 = read_f32(platform::rel(0x807C_E710usize));
    let global_19 = read_f32(platform::rel(0x807C_E744usize));
    let global_20 = read_f32(platform::rel(0x807C_E748usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x580) as u32, this as u32, platform::rel(0x8074_F0D0u32), 0, 0, 3, 0, 0, global_17, global_18, global_19, global_20);
    call1(0x8007_F900, (this + 0x580) as u32);
    call2(0x8016_A000, (this + 0x3F0) as u32, (this + 0x494) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1AB8u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074F960` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80064f50_8074f960(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        call1(0x8007_FDA0, (this + 0x49C) as u32);
        call1(0x8007_FDA0, (this + 0x580) as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074F9D0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8074f360_8074f9d0(this: usize) -> u32 {
    call1(platform::rel(0x8074_F360usize), this as u32);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8074FA20` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8007f950_8074fa20(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x49C));
    call1(0x8007_F950, arg3.wrapping_add(0x580));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074FA60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074fa60() {
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x8074FA70` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8007f950_8074fa70(arg3: u32) -> u32 {
    let result = call1(0x8007_F950, arg3.wrapping_add(0x49C));
    result
}

/// Writes fixed values, starting at `+0x6A5`.
///
/// # Original (untabled)
/// - Address: `0x8074FB20` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6a5_8074fb20(this: usize) {
    write_u8(this + 0x6A5, 0x10);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074FB30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074fb30() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8074FB40` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8074fb40(this: usize) -> u32 {
    let field_6a5 = u32::from(read_u8(this + 0x6A5));
    write_u8(this + 0x6A5, field_6a5.wrapping_sub(1) as u8);
    if field_6a5.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_1B38u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074FBC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074fbc0() {
}

/// Writes fixed values, starting at `+0x6A2`.
///
/// # Original (untabled)
/// - Address: `0x8074FC80` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6a2_8074fc80(this: usize) {
    write_u16(this + 0x6A2, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074FD50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074fd50() {
}

/// Writes fixed values, starting at `+0x6A0`.
///
/// # Original (untabled)
/// - Address: `0x8074FE50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6a0_8074fe50(this: usize) {
    write_u16(this + 0x6A0, 0xA000);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8074FF20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8074ff20() {
}

/// Writes fixed values, starting at `+0x6A2`.
///
/// # Original (untabled)
/// - Address: `0x8074FFF0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6a2_8074fff0(this: usize) {
    write_u16(this + 0x6A2, 0x2000);
}

/// Writes fixed values, starting at `+0x6A5`.
///
/// # Original (untabled)
/// - Address: `0x80750070` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_6a5_80750070(this: usize) {
    write_u8(this + 0x6A5, 0x40);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750080() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750200` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750200() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80750210` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80750210(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x1C) as usize;
    let result = call1(method, (this + 0x3F0) as u32);
    result
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807502D0` (`d_basesNP`), 1952 bytes.
pub unsafe fn step_through_8015f7c0_807502d0() -> u32 {
    // The original's frame of 0x190 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 98]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_2508usize));
    let global_2 = read_u32(platform::rel(0x8081_250Cusize));
    let global_3 = read_u32(platform::rel(0x8081_2510usize));
    let global_4 = read_u32(platform::rel(0x8081_2514usize));
    let global_5 = read_u32(platform::rel(0x8081_2518usize));
    let global_6 = read_u32(platform::rel(0x8081_251Cusize));
    let global_7 = read_u32(platform::rel(0x8081_2520usize));
    let global_8 = read_u32(platform::rel(0x8081_2524usize));
    let global_9 = read_u32(platform::rel(0x8081_2528usize));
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
    method_call(platform::rel(0x8083_1AB8u32), platform::rel(0x8081_2670u32), platform::rel(0x8081_2520u32), global_8, global_7, global_6, global_5, global_4);
    let local_164 = read_u32(stack + 0x15C);
    let local_168 = read_u32(stack + 0x160);
    let local_16c = read_u32(stack + 0x164);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_160 = read_u32(stack + 0x158);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    let local_154 = read_u32(stack + 0x14C);
    write_u32(platform::rel(0x8083_1AB8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1AC4usize), local_164);
    write_u32(platform::rel(0x8083_1AC8usize), local_168);
    write_u32(platform::rel(0x8083_1ACCusize), local_16c);
    write_u32(platform::rel(0x8083_1AD0usize), local_158);
    write_u32(platform::rel(0x8083_1AD4usize), local_15c);
    write_u32(platform::rel(0x8083_1AD8usize), local_160);
    write_u32(platform::rel(0x8083_1ADCusize), local_14c);
    write_u32(platform::rel(0x8083_1AE0usize), local_150);
    write_u32(platform::rel(0x8083_1AE4usize), local_154);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1AB8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1AA8u32), local_150, local_14c, local_160, local_15c, local_158);
    let global_10 = read_u32(platform::rel(0x8081_252Cusize));
    let global_11 = read_u32(platform::rel(0x8081_2530usize));
    let global_12 = read_u32(platform::rel(0x8081_2534usize));
    let global_13 = read_u32(platform::rel(0x8081_2538usize));
    let global_14 = read_u32(platform::rel(0x8081_253Cusize));
    let global_15 = read_u32(platform::rel(0x8081_2540usize));
    let global_16 = read_u32(platform::rel(0x8081_2544usize));
    let global_17 = read_u32(platform::rel(0x8081_2548usize));
    let global_18 = read_u32(platform::rel(0x8081_254Cusize));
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
    method_call(platform::rel(0x8083_1AF8u32), platform::rel(0x8081_2690u32), platform::rel(0x8081_2544u32), global_17, global_16, global_15, global_14, global_13);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x8083_1AF8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1B04usize), local_140);
    write_u32(platform::rel(0x8083_1B08usize), local_144);
    write_u32(platform::rel(0x8083_1B0Cusize), local_148);
    write_u32(platform::rel(0x8083_1B10usize), local_134);
    write_u32(platform::rel(0x8083_1B14usize), local_138);
    write_u32(platform::rel(0x8083_1B18usize), local_13c);
    write_u32(platform::rel(0x8083_1B1Cusize), local_128);
    write_u32(platform::rel(0x8083_1B20usize), local_12c);
    write_u32(platform::rel(0x8083_1B24usize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1AF8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1AE8u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_19 = read_u32(platform::rel(0x8081_2550usize));
    let global_20 = read_u32(platform::rel(0x8081_2554usize));
    let global_21 = read_u32(platform::rel(0x8081_2558usize));
    let global_22 = read_u32(platform::rel(0x8081_255Cusize));
    let global_23 = read_u32(platform::rel(0x8081_2560usize));
    let global_24 = read_u32(platform::rel(0x8081_2564usize));
    let global_25 = read_u32(platform::rel(0x8081_2568usize));
    let global_26 = read_u32(platform::rel(0x8081_256Cusize));
    let global_27 = read_u32(platform::rel(0x8081_2570usize));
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
    method_call(platform::rel(0x8083_1B38u32), platform::rel(0x8081_26B4u32), platform::rel(0x8081_2568u32), global_26, global_25, global_24, global_23, global_22);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8083_1B38usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1B44usize), local_11c);
    write_u32(platform::rel(0x8083_1B48usize), local_120);
    write_u32(platform::rel(0x8083_1B4Cusize), local_124);
    write_u32(platform::rel(0x8083_1B50usize), local_110);
    write_u32(platform::rel(0x8083_1B54usize), local_114);
    write_u32(platform::rel(0x8083_1B58usize), local_118);
    write_u32(platform::rel(0x8083_1B5Cusize), local_104);
    write_u32(platform::rel(0x8083_1B60usize), local_108);
    write_u32(platform::rel(0x8083_1B64usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1B38u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1B28u32), local_108, local_104, local_118, local_114, local_110);
    let global_28 = read_u32(platform::rel(0x8081_2574usize));
    let global_29 = read_u32(platform::rel(0x8081_2578usize));
    let global_30 = read_u32(platform::rel(0x8081_257Cusize));
    let global_31 = read_u32(platform::rel(0x8081_2580usize));
    let global_32 = read_u32(platform::rel(0x8081_2584usize));
    let global_33 = read_u32(platform::rel(0x8081_2588usize));
    let global_34 = read_u32(platform::rel(0x8081_258Cusize));
    let global_35 = read_u32(platform::rel(0x8081_2590usize));
    let global_36 = read_u32(platform::rel(0x8081_2594usize));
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
    method_call(platform::rel(0x8083_1B78u32), platform::rel(0x8081_26D8u32), platform::rel(0x8081_258Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8083_1B78usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1B84usize), local_f8);
    write_u32(platform::rel(0x8083_1B88usize), local_fc);
    write_u32(platform::rel(0x8083_1B8Cusize), local_100);
    write_u32(platform::rel(0x8083_1B90usize), local_ec);
    write_u32(platform::rel(0x8083_1B94usize), local_f0);
    write_u32(platform::rel(0x8083_1B98usize), local_f4);
    write_u32(platform::rel(0x8083_1B9Cusize), local_e0);
    write_u32(platform::rel(0x8083_1BA0usize), local_e4);
    write_u32(platform::rel(0x8083_1BA4usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1B78u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1B68u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_37 = read_u32(platform::rel(0x8081_2598usize));
    let global_38 = read_u32(platform::rel(0x8081_259Cusize));
    let global_39 = read_u32(platform::rel(0x8081_25A0usize));
    let global_40 = read_u32(platform::rel(0x8081_25A4usize));
    let global_41 = read_u32(platform::rel(0x8081_25A8usize));
    let global_42 = read_u32(platform::rel(0x8081_25ACusize));
    let global_43 = read_u32(platform::rel(0x8081_25B0usize));
    let global_44 = read_u32(platform::rel(0x8081_25B4usize));
    let global_45 = read_u32(platform::rel(0x8081_25B8usize));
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
    method_call(platform::rel(0x8083_1BB8u32), platform::rel(0x8081_2700u32), platform::rel(0x8081_25B0u32), global_44, global_43, global_42, global_41, global_40);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8083_1BB8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1BC4usize), local_d4);
    write_u32(platform::rel(0x8083_1BC8usize), local_d8);
    write_u32(platform::rel(0x8083_1BCCusize), local_dc);
    write_u32(platform::rel(0x8083_1BD0usize), local_c8);
    write_u32(platform::rel(0x8083_1BD4usize), local_cc);
    write_u32(platform::rel(0x8083_1BD8usize), local_d0);
    write_u32(platform::rel(0x8083_1BDCusize), local_bc);
    write_u32(platform::rel(0x8083_1BE0usize), local_c0);
    write_u32(platform::rel(0x8083_1BE4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1BB8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1BA8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_46 = read_u32(platform::rel(0x8081_25BCusize));
    let global_47 = read_u32(platform::rel(0x8081_25C0usize));
    let global_48 = read_u32(platform::rel(0x8081_25C4usize));
    let global_49 = read_u32(platform::rel(0x8081_25C8usize));
    let global_50 = read_u32(platform::rel(0x8081_25CCusize));
    let global_51 = read_u32(platform::rel(0x8081_25D0usize));
    let global_52 = read_u32(platform::rel(0x8081_25D4usize));
    let global_53 = read_u32(platform::rel(0x8081_25D8usize));
    let global_54 = read_u32(platform::rel(0x8081_25DCusize));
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
    method_call(platform::rel(0x8083_1BF8u32), platform::rel(0x8081_2724u32), platform::rel(0x8081_25D4u32), global_53, global_52, global_51, global_50, global_49);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8083_1BF8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1C04usize), local_b0);
    write_u32(platform::rel(0x8083_1C08usize), local_b4);
    write_u32(platform::rel(0x8083_1C0Cusize), local_b8);
    write_u32(platform::rel(0x8083_1C10usize), local_a4);
    write_u32(platform::rel(0x8083_1C14usize), local_a8);
    write_u32(platform::rel(0x8083_1C18usize), local_ac);
    write_u32(platform::rel(0x8083_1C1Cusize), local_98);
    write_u32(platform::rel(0x8083_1C20usize), local_9c);
    write_u32(platform::rel(0x8083_1C24usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1BF8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1BE8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_55 = read_u32(platform::rel(0x8081_25E0usize));
    let global_56 = read_u32(platform::rel(0x8081_25E4usize));
    let global_57 = read_u32(platform::rel(0x8081_25E8usize));
    let global_58 = read_u32(platform::rel(0x8081_25ECusize));
    let global_59 = read_u32(platform::rel(0x8081_25F0usize));
    let global_60 = read_u32(platform::rel(0x8081_25F4usize));
    let global_61 = read_u32(platform::rel(0x8081_25F8usize));
    let global_62 = read_u32(platform::rel(0x8081_25FCusize));
    let global_63 = read_u32(platform::rel(0x8081_2600usize));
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
    method_call(platform::rel(0x8083_1C38u32), platform::rel(0x8081_2748u32), platform::rel(0x8081_25F8u32), global_62, global_61, global_60, global_59, global_58);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_1C38usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1C44usize), local_8c);
    write_u32(platform::rel(0x8083_1C48usize), local_90);
    write_u32(platform::rel(0x8083_1C4Cusize), local_94);
    write_u32(platform::rel(0x8083_1C50usize), local_80);
    write_u32(platform::rel(0x8083_1C54usize), local_84);
    write_u32(platform::rel(0x8083_1C58usize), local_88);
    write_u32(platform::rel(0x8083_1C5Cusize), local_74);
    write_u32(platform::rel(0x8083_1C60usize), local_78);
    write_u32(platform::rel(0x8083_1C64usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1C38u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1C28u32), local_78, local_74, local_88, local_84, local_80);
    let global_64 = read_u32(platform::rel(0x8081_2604usize));
    let global_65 = read_u32(platform::rel(0x8081_2608usize));
    let global_66 = read_u32(platform::rel(0x8081_260Cusize));
    let global_67 = read_u32(platform::rel(0x8081_2610usize));
    let global_68 = read_u32(platform::rel(0x8081_2614usize));
    let global_69 = read_u32(platform::rel(0x8081_2618usize));
    let global_70 = read_u32(platform::rel(0x8081_261Cusize));
    let global_71 = read_u32(platform::rel(0x8081_2620usize));
    let global_72 = read_u32(platform::rel(0x8081_2624usize));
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
    method_call(platform::rel(0x8083_1C78u32), platform::rel(0x8081_2768u32), platform::rel(0x8081_261Cu32), global_71, global_70, global_69, global_68, global_67);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_1C78usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1C84usize), local_68);
    write_u32(platform::rel(0x8083_1C88usize), local_6c);
    write_u32(platform::rel(0x8083_1C8Cusize), local_70);
    write_u32(platform::rel(0x8083_1C90usize), local_5c);
    write_u32(platform::rel(0x8083_1C94usize), local_60);
    write_u32(platform::rel(0x8083_1C98usize), local_64);
    write_u32(platform::rel(0x8083_1C9Cusize), local_50);
    write_u32(platform::rel(0x8083_1CA0usize), local_54);
    write_u32(platform::rel(0x8083_1CA4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1C78u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1C68u32), local_54, local_50, local_64, local_60, local_5c);
    let global_73 = read_u32(platform::rel(0x8081_2628usize));
    let global_74 = read_u32(platform::rel(0x8081_262Cusize));
    let global_75 = read_u32(platform::rel(0x8081_2630usize));
    let global_76 = read_u32(platform::rel(0x8081_2634usize));
    let global_77 = read_u32(platform::rel(0x8081_2638usize));
    let global_78 = read_u32(platform::rel(0x8081_263Cusize));
    let global_79 = read_u32(platform::rel(0x8081_2640usize));
    let global_80 = read_u32(platform::rel(0x8081_2644usize));
    let global_81 = read_u32(platform::rel(0x8081_2648usize));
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
    method_call(platform::rel(0x8083_1CB8u32), platform::rel(0x8081_278Cu32), platform::rel(0x8081_2640u32), global_80, global_79, global_78, global_77, global_76);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1CB8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1CC4usize), local_44);
    write_u32(platform::rel(0x8083_1CC8usize), local_48);
    write_u32(platform::rel(0x8083_1CCCusize), local_4c);
    write_u32(platform::rel(0x8083_1CD0usize), local_38);
    write_u32(platform::rel(0x8083_1CD4usize), local_3c);
    write_u32(platform::rel(0x8083_1CD8usize), local_40);
    write_u32(platform::rel(0x8083_1CDCusize), local_2c);
    write_u32(platform::rel(0x8083_1CE0usize), local_30);
    write_u32(platform::rel(0x8083_1CE4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1CB8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1CA8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_82 = read_u32(platform::rel(0x8081_264Cusize));
    let global_83 = read_u32(platform::rel(0x8081_2650usize));
    let global_84 = read_u32(platform::rel(0x8081_2654usize));
    let global_85 = read_u32(platform::rel(0x8081_2658usize));
    let global_86 = read_u32(platform::rel(0x8081_265Cusize));
    let global_87 = read_u32(platform::rel(0x8081_2660usize));
    let global_88 = read_u32(platform::rel(0x8081_2664usize));
    let global_89 = read_u32(platform::rel(0x8081_2668usize));
    let global_90 = read_u32(platform::rel(0x8081_266Cusize));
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
    method_call(platform::rel(0x8083_1CF8u32), platform::rel(0x8081_27ACu32), platform::rel(0x8081_2664u32), global_89, global_88, global_87, global_86, global_85);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1CF8usize), platform::rel(0x8081_27CCu32));
    write_u32(platform::rel(0x8083_1D04usize), local_20);
    write_u32(platform::rel(0x8083_1D08usize), local_24);
    write_u32(platform::rel(0x8083_1D0Cusize), local_28);
    write_u32(platform::rel(0x8083_1D10usize), local_14);
    write_u32(platform::rel(0x8083_1D14usize), local_18);
    write_u32(platform::rel(0x8083_1D18usize), local_1c);
    write_u32(platform::rel(0x8083_1D1Cusize), global_82);
    write_u32(platform::rel(0x8083_1D20usize), local_c);
    write_u32(platform::rel(0x8083_1D24usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x8083_1CF8u32), platform::rel(0x8075_0A70u32), platform::rel(0x8083_1CE8u32), local_c, global_82, local_1c, local_18, local_14);
    result_20
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80750AD0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80750ad0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80750B60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80750b60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80750C60` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_80750e20_80750c60(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x514, field_4 & 0xF);
    write_u32(this + 0x518, field_4 >> 28);
    if field_4 >> 28 == 0 {
        write_u32(this + 0x51C, 4);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8083_1DD0u32));
    } else {
        let result_2 = call2(platform::rel(0x8075_0E20usize), this as u32, field_4 & 0xF);
        if result_2 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394_2 + 0x18) as usize;
            call2(method, (this + 0x394) as u32, platform::rel(0x8083_1D50u32));
        } else {
            call2(platform::rel(0x8075_0E10usize), this as u32, result_2);
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_3 + 0x18) as usize;
            call2(method_3, (this + 0x394) as u32, platform::rel(0x8083_1D90u32));
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80750D80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80750d80() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80750D90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80750d90() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750e90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750F00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750f00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750F10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750f10() {
}

/// Writes fixed values, starting at `+0x51C`.
///
/// # Original (untabled)
/// - Address: `0x80750F80` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_51c_80750f80(this: usize) {
    write_u32(this + 0x51C, 2);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80750F90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80750f90() {
}

/// Calls `0x80750DB0`.
///
/// # Original (untabled)
/// - Address: `0x80750FA0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_80750db0_80750fa0(this: usize) -> u32 {
    let field_51c = read_u32(this + 0x51C);
    if field_51c != 0 {
        write_u32(this + 0x51C, field_51c.wrapping_sub(1));
    }
    let field_51c_2 = read_u32(this + 0x51C);
    if field_51c_2 != 0 {
        return this as u32;
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x51C, (((field_4 >> 4) & 0xF).wrapping_add(1)).wrapping_mul(0x3C));
    let result = call2(platform::rel(0x8075_0DB0usize), this as u32, (field_4 >> 4) & 0xF);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80750FE0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80750fe0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x430), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751340` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80751340(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807513D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807513d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807514B0` (`d_basesNP`), 84 bytes.
pub unsafe fn call_slot_18_807514b0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D8, field_4 >> 28);
    write_u32(this + 0x3D0, (((field_4 >> 4) & 0xF).wrapping_add(1)).wrapping_mul(0x3C));
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call3(method, (this + 0x394) as u32, platform::rel(0x8083_1E10u32), ((field_4 >> 4) & 0xF).wrapping_add(1));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80751510` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_80751510(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80751540` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80751540() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80751550` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80751550() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80751560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80751560() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80751570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80751570() {
}

/// Stores 4 fields, starting at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x80751580` (`d_basesNP`), 72 bytes.
pub unsafe fn copy_into_3d0_80751580(this: usize) {
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 != 0 {
        write_u32(this + 0x3D0, field_3d0.wrapping_sub(1));
        write_u8(this + 0x3DC, 0);
    }
    let field_3d0_2 = read_u32(this + 0x3D0);
    if field_3d0_2 != 0 {
        return;
    }
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x3DC, 1);
    write_u32(this + 0x3D0, ((field_4 & 0xF).wrapping_add(1)).wrapping_mul(0x3C));
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807515D0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_807515d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80751630` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80751630() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_2B00usize));
    let global_2 = read_u32(platform::rel(0x8081_2B0Cusize));
    let global_3 = read_u32(platform::rel(0x8081_2B04usize));
    let global_4 = read_u32(platform::rel(0x8081_2B08usize));
    let global_5 = read_u32(platform::rel(0x8081_2B10usize));
    let global_6 = read_u32(platform::rel(0x8081_2B14usize));
    let global_7 = read_u32(platform::rel(0x8081_2B18usize));
    let global_8 = read_u32(platform::rel(0x8081_2B1Cusize));
    let global_9 = read_u32(platform::rel(0x8081_2B20usize));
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
    method_call(platform::rel(0x8083_1E10u32), platform::rel(0x8081_2B24u32), platform::rel(0x8081_2B18u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1E10usize), platform::rel(0x8081_2B48u32));
    write_u32(platform::rel(0x8083_1E1Cusize), local_20);
    write_u32(platform::rel(0x8083_1E20usize), local_24);
    write_u32(platform::rel(0x8083_1E24usize), local_28);
    write_u32(platform::rel(0x8083_1E28usize), local_14);
    write_u32(platform::rel(0x8083_1E2Cusize), local_18);
    write_u32(platform::rel(0x8083_1E30usize), local_1c);
    write_u32(platform::rel(0x8083_1E34usize), local_8);
    write_u32(platform::rel(0x8083_1E38usize), local_c);
    write_u32(platform::rel(0x8083_1E3Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_1E10u32), platform::rel(0x8075_1740u32), platform::rel(0x8083_1E00u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807517A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807517a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80751830` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80751830(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751960` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_800437d0_80751960(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8004_37D0, (this + 0xDC) as u32, (this + 0xB4) as u32);
    let global = read_f32(platform::rel(0x807C_E7A0usize));
    let global_2 = read_f32(platform::rel(0x807C_E79Cusize));
    write_f32(stack, global_2);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    write_u32(this + 0x500, 4);
    write_f32(this + 0x4CC, global_2);
    write_f32(this + 0x4D0, global);
    write_f32(this + 0x4D4, global);
    write_u32(this + 0x504, 0);
    write_u16(this + 0x4F0, 0);
    write_u16(this + 0x4F2, 0);
    write_u16(this + 0x4F4, 0);
    let method_call = platform::guest_fn!(0x800C_06C0, fn(u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_E7A4usize));
    let global_4 = read_f32(platform::rel(0x807C_E7A0usize));
    let global_5 = read_f32(0x8042_B7A8);
    write_f32(this + 0xDC, global_3);
    let global_6 = read_f32(platform::rel(0x807C_E7A8usize));
    let global_7 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x552, global_7 as u8);
    let global_8 = read_f32(platform::rel(0x807C_E7ACusize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x508) as u32, this as u32, 0, 1, 0, global_4, global_4, global_5, global_6, global_8);
    write_u32(this + 0x544, 4);
    call1(0x800D_AE80, (this + 0x508) as u32);
    let global_9 = read_f32(platform::rel(0x807C_E7B0usize));
    let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, global_9);
    let global_10 = read_f32(platform::rel(0x807C_E7A0usize));
    let global_11 = read_f32(platform::rel(0x807C_E7B0usize));
    let global_12 = read_f32(platform::rel(0x807C_E7B4usize));
    write_f32(this + 0x320, global_10);
    write_f32(this + 0x324, global_10);
    write_f32(this + 0x318, global_11);
    write_f32(this + 0x31C, global_12);
    write_f32(this + 0xD0, global_10);
    write_f32(this + 0xD4, global_10);
    write_f32(this + 0xD8, global_10);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8083_1E50u32), global_11, global_10);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751AA0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80064f50_80751aa0(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        let object_508 = read_u32(this + 0x508) as usize;
        let method = read_u32(object_508 + 0xC) as usize;
        call1(method, (this + 0x508) as u32);
        let global = read_f32(platform::rel(0x807C_E7B0usize));
        let method_call = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32) -> u32);
        method_call((this + 0x3D4) as u32, (this + 0xAC) as u32, global);
    }
    1
}

/// Calls `0x800DAED0`.
///
/// # Original (untabled)
/// - Address: `0x80751B50` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800daed0_80751b50(arg3: u32) -> u32 {
    call1(0x800D_AED0, arg3.wrapping_add(0x508));
    1
}

/// Stores 7 fields, starting at `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x80751B80` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_114_80751b80(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_E7A0usize));
    let global_2 = read_f32(platform::rel(0x807C_E7B8usize));
    let global_3 = read_f32(platform::rel(0x807C_E7BCusize));
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_3);
    write_f32(this + 0xFC, global);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80751BC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80751bc0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80751C50` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80751c50(this: usize) -> f32 {
    let pointer = read_u32(0x8042_A100) as usize;
    let global = read_f32(platform::rel(0x807C_E7A0usize));
    let field_8c0 = read_f32(pointer + 0x8C0);
    write_f32(this + 0xE8, field_8c0);
    write_f32(this + 0xEC, global);
    write_u16(this + 0x568, 0);
    field_8c0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80751C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80751c80() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751D10` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_800dae00_80751d10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x508) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x508), 0);
        }
        if arg3.wrapping_add(0x3D4) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x3F4), 0x8016_9D20, 0x40, 3);
            call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        }
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751DC0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80751dc0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_2C70usize));
    let global_2 = read_u32(platform::rel(0x8081_2C74usize));
    let global_3 = read_u32(platform::rel(0x8081_2C78usize));
    let global_4 = read_u32(platform::rel(0x8081_2C7Cusize));
    let global_5 = read_u32(platform::rel(0x8081_2C80usize));
    let global_6 = read_u32(platform::rel(0x8081_2C84usize));
    let global_7 = read_u32(platform::rel(0x8081_2C88usize));
    let global_8 = read_u32(platform::rel(0x8081_2C8Cusize));
    let global_9 = read_u32(platform::rel(0x8081_2C90usize));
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
    method_call(platform::rel(0x8083_1E50u32), platform::rel(0x8081_2CB8u32), platform::rel(0x8081_2C88u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1E50usize), platform::rel(0x8081_2CF0u32));
    write_u32(platform::rel(0x8083_1E5Cusize), local_44);
    write_u32(platform::rel(0x8083_1E60usize), local_48);
    write_u32(platform::rel(0x8083_1E64usize), local_4c);
    write_u32(platform::rel(0x8083_1E68usize), local_38);
    write_u32(platform::rel(0x8083_1E6Cusize), local_3c);
    write_u32(platform::rel(0x8083_1E70usize), local_40);
    write_u32(platform::rel(0x8083_1E74usize), local_2c);
    write_u32(platform::rel(0x8083_1E78usize), local_30);
    write_u32(platform::rel(0x8083_1E7Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1E50u32), platform::rel(0x8075_1F80u32), platform::rel(0x8083_1E40u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8081_2C94usize));
    let global_11 = read_u32(platform::rel(0x8081_2C98usize));
    let global_12 = read_u32(platform::rel(0x8081_2C9Cusize));
    let global_13 = read_u32(platform::rel(0x8081_2CA0usize));
    let global_14 = read_u32(platform::rel(0x8081_2CA4usize));
    let global_15 = read_u32(platform::rel(0x8081_2CA8usize));
    let global_16 = read_u32(platform::rel(0x8081_2CACusize));
    let global_17 = read_u32(platform::rel(0x8081_2CB0usize));
    let global_18 = read_u32(platform::rel(0x8081_2CB4usize));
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
    method_call(platform::rel(0x8083_1E90u32), platform::rel(0x8081_2CD4u32), platform::rel(0x8081_2CACu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1E90usize), platform::rel(0x8081_2CF0u32));
    write_u32(platform::rel(0x8083_1E9Cusize), local_20);
    write_u32(platform::rel(0x8083_1EA0usize), local_24);
    write_u32(platform::rel(0x8083_1EA4usize), local_28);
    write_u32(platform::rel(0x8083_1EA8usize), local_14);
    write_u32(platform::rel(0x8083_1EACusize), local_18);
    write_u32(platform::rel(0x8083_1EB0usize), local_1c);
    write_u32(platform::rel(0x8083_1EB4usize), global_10);
    write_u32(platform::rel(0x8083_1EB8usize), local_c);
    write_u32(platform::rel(0x8083_1EBCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8083_1E90u32), platform::rel(0x8075_1F80u32), platform::rel(0x8083_1E80u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80751FE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80751fe0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80752070` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80752070(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807521A0` (`d_basesNP`), 156 bytes.
pub unsafe fn create_807521a0() -> u32 {
    let result = call1(0x8016_28C0, 0x4C0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_2DC0u32));
        call2(0x8006_9020, result.wrapping_add(0x3D4), platform::rel(0x8081_2DC0u32));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F4));
        write_u32(result.wrapping_add(0x434) as usize, 0);
        write_u32(result.wrapping_add(0x438) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x43C) as usize, 0);
        write_u32(result.wrapping_add(0x440) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x444));
        write_u32(result.wrapping_add(0x438) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x460) as usize, 0);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80752490` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_800ebb70_80752490(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4a8 = read_u32(this + 0x4A8);
    if field_4a8 != 0 {
        write_u32(this + 0x4A8, field_4a8.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_4a8);
    let field_4a4 = read_u32(this + 0x4A4);
    let global = read_u32(0x8042_A100);
    call3(0x800E_BB70, global, (this + 0xAC) as u32, field_4a4);
    call1(platform::rel(0x8075_29B0usize), this as u32);
    call1(platform::rel(0x8075_2730usize), this as u32);
    let object_438 = read_u32(this + 0x438) as usize;
    let method_2 = read_u32(object_438 + 0x14) as usize;
    call1(method_2, (this + 0x438) as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_46c = read_f32(this + 0x46C);
    let field_b0 = read_f32(this + 0xB0);
    let field_468 = read_f32(this + 0x468);
    let field_ac = read_f32(this + 0xAC);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 8, fsubs(f64::from(field_b4), f64::from(field_46c)));
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(field_468)));
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(field_464)));
    write_f32(this + 0x470, fsubs(f64::from(field_ac), f64::from(field_464)));
    write_f32(this + 0x474, fsubs(f64::from(field_b0), f64::from(field_468)));
    write_f32(this + 0x478, fsubs(f64::from(field_b4), f64::from(field_46c)));
    let method_call = platform::guest_fn!(platform::rel(0x8075_2B90usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_ac, fsubs(f64::from(field_b0), f64::from(field_468)), fsubs(f64::from(field_b4), f64::from(field_46c)));
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80752570` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80752570(this: usize) -> u32 {
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method = read_u32(object_3f4 + 0x14) as usize;
    call1(method, (this + 0x3F4) as u32);
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80752C30` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80752c30(this: usize) {
    let global = read_f32(platform::rel(0x807C_E810usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80752C50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80752c50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80752C60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80752c60() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80752C70` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80752c70(this: usize) {
    let global = read_f32(platform::rel(0x807C_E810usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80752C90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80752c90() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80752CE0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80752ce0(this: usize) {
    let global = read_f32(platform::rel(0x807C_E810usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80752D00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80752d00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80752D50` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801676a0_80752d50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x438), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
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
/// - Address: `0x807530B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807530b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80753140` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80753140(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80753680` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_800eaac0_80753680(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_E894usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 8, field_b4);
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global)));
    let field_1a4bc = read_f32(this + 0x0001_A4BC);
    let field_1a4c0 = read_f32(this + 0x0001_A4C0);
    let method_call = platform::guest_fn!(0x800E_AAC0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x3D0) as u32, stack as u32, (this + 0x0002_0000) as u32, field_1a4bc, field_1a4c0, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4_2 = read_f32(this + 0xB4);
    write_f32(this + 0xD780, field_ac_2);
    write_f32(this + 0xD784, field_b0_2);
    write_f32(this + 0xD788, field_b4_2);
    let method_call = platform::guest_fn!(0x800E_CAE0, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x514) as u32, (this + 0x0001_0000) as u32, field_b0_2, field_ac_2);
    let global_2 = read_u32(0x8042_A100);
    let field_1a4b8 = read_u32(this + 0x0001_A4B8);
    call3(0x800E_BB70, global_2, (this + 0xAC) as u32, field_1a4b8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80753740` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_800ede10_80753740(arg3: u32) -> u32 {
    call1(0x800E_DE10, arg3.wrapping_add(0x514));
    call2(0x800E_AB20, arg3.wrapping_add(0x3D0), 0x5A);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807538C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807538c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807538D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807538d0() {
}

/// Stores 2 fields, starting at `+0x1A498`.
///
/// # Original (untabled)
/// - Address: `0x807539B0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_1a498_807539b0(this: usize) {
    let field_1a4a4 = read_u32(this + 0x0001_A4A4);
    write_u32(this + 0x0001_A498, 0);
    write_u8(this + 0x348, field_1a4a4 as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807539D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807539d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80753B00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80753b00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80753B10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80753b10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80753FC0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80753fc0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80754050` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80754050(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80754290` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_80754430_80754290(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_E8B4usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_u8(this + 0x0001_A4B0, 0);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x0001_A4B1, 1);
    write_u32(this + 0x0001_A4A0, 0);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x0001_A488, field_ac);
    write_f32(this + 0x0001_A48C, field_b0);
    write_f32(this + 0x0001_A490, global);
    let method_call = platform::guest_fn!(platform::rel(0x8075_4430usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, 0, (this + 0x0002_0000) as u32, field_ac, global);
    call2(platform::rel(0x8075_4570usize), this as u32, field_4);
    let result_3 = call1(platform::rel(0x8075_4670usize), this as u32);
    if result_3 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8083_2050u32));
    } else {
        call2(platform::rel(0x8075_46B0usize), this as u32, result_3);
        call1(platform::rel(0x8075_46C0usize), this as u32);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8083_2090u32));
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80754720` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80754720() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80754730` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80754730() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807547B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807547b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807547C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807547c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80754850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80754850() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80754860` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80754860() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807548D0` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_802dca98_807548d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80754D10` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80754d10(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80754DA0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80754da0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80754EA0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_807550e0_80754ea0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, (field_4 & 0xF) as u8);
    write_u32(this + 0x514, (field_4 >> 4) & 0xF);
    call2(platform::rel(0x8075_50E0usize), this as u32, field_4 & 0xF);
    let global = read_f32(platform::rel(0x807C_E8D0usize));
    let global_2 = read_f32(platform::rel(0x807C_E8CCusize));
    write_f32(this + 0xB4, global_2);
    let global_3 = read_f32(platform::rel(0x807C_E8D4usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x430) as u32, this as u32, 0, 0, 0, 1, field_38f, global, global, global_3);
    write_u32(this + 0x4FC, 8);
    write_u32(this + 0x500, 0xE000_0000);
    call1(0x8007_F900, (this + 0x430) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_2110u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80754F60` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8007fda0_80754f60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x430) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80754FC0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_801c0bd0_80754fc0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E8D8usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x14, global);
    write_f32(stack + 0x18, global);
    write_f32(stack + 0x1C, global);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, platform::rel(0x807D_0000u32), field_102, field_100, field_ac, field_b0, field_b4);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (stack + 0x14) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x807550B0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_807550b0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x430));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80755190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80755190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807551A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807551a0() {
}

/// Stores 2 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x807551B0` (`d_basesNP`), 84 bytes.
pub unsafe fn copy_into_104_807551b0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_348 != 0 {
        let field_514 = read_u32(this + 0x514);
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        let field_7f831724 = read_u16(((field_514 << 1).wrapping_add(platform::rel(0x807C_E8DCu32))) as usize) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_add(field_7f831724) as u16);
        return;
    }
    let field_514_2 = read_u32(this + 0x514);
    let field_104_2 = read_u16(this + 0x104) as i16 as u32;
    let field_7f831724_2 = read_u16(((field_514_2 << 1).wrapping_add(platform::rel(0x807C_E8DCu32))) as usize) as i16 as u32;
    write_u16(this + 0x104, field_104_2.wrapping_sub(field_7f831724_2) as u16);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80755210` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80755210(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x430), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80755400` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80755400(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80755490` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80755490(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80755590` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_8007fa40_80755590(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E8F0usize));
    let field_4 = read_u32(this + 4);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global)));
    if (field_4 >> 16) & 1 == 1 {
        let global_2 = read_f32(platform::rel(0x807C_E8F4usize));
        write_f32(this + 0xB4, global_2);
    }
    write_u32(stack + 0xC, 5u32 ^ 0x8000_0000);
    let global_3 = read_f32(platform::rel(0x807C_E8FCusize));
    write_u32(stack + 8, 0x4330_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E908usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E908usize) + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack, 0x4330_0000);
    let global_5 = read_f32(platform::rel(0x807C_E8F8usize));
    write_u32(stack + 4, 2u32 ^ 0x8000_0000);
    let global_6 = read_f32(platform::rel(0x807C_E900usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_7 = read_f32(platform::rel(0x807C_E904usize));
    let field_7f831714 = u32::from(read_u8((((field_4 >> 16) & 1).wrapping_add(platform::rel(0x807C_E8ECu32))) as usize));
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_3);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x3F4) as u32, this as u32, 0, 0, 0, field_7f831714, 0, 0, -((f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32)) as f32), (f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_10, global_4))) as f32)) as f32, (f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32)) as f32, fadds(f64::from(global_7), f64::from(-((f64::from(global_6) * f64::from((f64::from(global_5) * f64::from(fsubs(local_10, global_4))) as f32)) as f32))), fsubs(local_8, global_4), (f64::from(global_5) * f64::from(fsubs(local_10, global_4))) as f32);
    call1(0x8007_F900, (this + 0x3F4) as u32);
    call1(platform::rel(0x8075_5820usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807556E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_807556e0(this: usize) -> u32 {
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807558D0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_807558d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807559C0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_80755d30_807559c0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E920usize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 8, 0x4330_0000);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x514, field_ac);
    write_f32(this + 0x518, field_b0);
    write_f32(this + 0x51C, global);
    write_u8(this + 0x348, ((field_4 >> 8) & 0xF) as u8);
    write_u32(this + 0x55C, field_4 & 0xF);
    write_u32(this + 0x558, field_4 >> 24);
    write_u32(this + 0x560, (field_4 >> 12) & 3);
    let method_call = platform::guest_fn!(platform::rel(0x8075_5D30usize), fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_4 >> 24, field_4 & 0xF, (field_4 >> 8) & 0xF, 0x4330_0000, field_4, field_ac, global);
    let field_55c = read_u32(this + 0x55C);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    let chosen_4: f32;
    if field_55c == 0 {
        write_u32(stack + 4, (field_4 >> 4) & 0xF);
        let field_b0_2 = read_f32(this + 0xB0);
        write_u32(stack + 0xC, (field_4 >> 4) & 0xF);
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E930usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E930usize) + 4)));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
        let global_3 = read_f32(platform::rel(0x807C_E924usize));
        write_f32(this + 0x540, field_b0_2);
        write_f32(this + 0x53C, fsubs(f64::from(field_b0_2), f64::from((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32)));
        write_f32(this + 0x538, fadds(f64::from(field_b0_2), f64::from((f64::from(global_3) * f64::from(fsubs(local_10, global_2))) as f32)));
        chosen = fsubs(f64::from(field_b0_2), f64::from((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32));
        chosen_2 = field_b0_2;
        chosen_3 = global_3;
        chosen_4 = global_2 as f32;
    } else {
        write_u32(stack + 4, (field_4 >> 4) & 0xF);
        let field_ac_2 = read_f32(this + 0xAC);
        write_u32(stack + 0xC, (field_4 >> 4) & 0xF);
        let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E930usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E930usize) + 4)));
        let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let local_10_2 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
        let global_5 = read_f32(platform::rel(0x807C_E924usize));
        write_f32(this + 0x540, field_ac_2);
        write_f32(this + 0x53C, fsubs(f64::from(field_ac_2), f64::from((f64::from(global_5) * f64::from(fsubs(local_8_2, global_4))) as f32)));
        write_f32(this + 0x538, fadds(f64::from(field_ac_2), f64::from((f64::from(global_5) * f64::from(fsubs(local_10_2, global_4))) as f32)));
        chosen = fsubs(f64::from(field_ac_2), f64::from((f64::from(global_5) * f64::from(fsubs(local_8_2, global_4))) as f32));
        chosen_2 = field_ac_2;
        chosen_3 = global_5;
        chosen_4 = global_4 as f32;
    }
    let field_560 = read_u32(this + 0x560);
    let global_6 = read_f32(platform::rel(0x807C_E928usize));
    write_f32(this + 0xDC, global_6);
    write_f32(this + 0xE0, global_6);
    write_f32(this + 0xE4, global_6);
    write_f32(this + 0x52C, global_6);
    write_f32(this + 0x530, global_6);
    write_f32(this + 0x534, global_6);
    if field_560 == 0 {
        let field_38f = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x430) as u32, this as u32, platform::rel(0x8083_2200u32), 3, field_38f, (this + 0x52C) as u32, chosen, chosen_2, chosen_3, chosen_4);
    } else {
        if field_560 == 1 {
            let field_38f_2 = u32::from(read_u8(this + 0x38F));
            let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x430) as u32, this as u32, platform::rel(0x8083_221Cu32), 3, field_38f_2, (this + 0x52C) as u32, chosen, chosen_2, chosen_3, chosen_4);
        } else {
            if field_560 == 2 {
                let field_38f_3 = u32::from(read_u8(this + 0x38F));
                let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                method_call((this + 0x430) as u32, this as u32, platform::rel(0x8083_2238u32), 3, field_38f_3, (this + 0x52C) as u32, chosen, chosen_2, chosen_3, chosen_4);
            } else {
                let field_38f_4 = u32::from(read_u8(this + 0x38F));
                let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                method_call((this + 0x430) as u32, this as u32, platform::rel(0x8083_2254u32), 3, field_38f_4, (this + 0x52C) as u32, chosen, chosen_2, chosen_3, chosen_4);
            }
        }
    }
    write_u32(this + 0x4FC, 8);
    write_u32(this + 0x500, 0xE000_0000);
    call1(0x8007_F900, (this + 0x430) as u32);
    let global_7 = read_f32(platform::rel(0x807C_E92Cusize));
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_7);
    if (field_4 >> 4) & 0xF == 0 {
        write_u32(this + 0x55C, 2);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x18) as usize;
        call2(method_3, (this + 0x394) as u32, platform::rel(0x8083_2150u32));
    } else {
        let field_55c_2 = read_u32(this + 0x55C);
        if field_55c_2 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, platform::rel(0x8083_2190u32));
        } else {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394_3 + 0x18) as usize;
            call2(method, (this + 0x394) as u32, platform::rel(0x8083_21D0u32));
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80755C40` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8007fda0_80755c40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x430) as u32);
    call1(platform::rel(0x8075_5DF0usize), this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_51c = read_f32(this + 0x51C);
    let field_b0 = read_f32(this + 0xB0);
    let field_518 = read_f32(this + 0x518);
    let field_ac = read_f32(this + 0xAC);
    let field_514 = read_f32(this + 0x514);
    write_f32(this + 0x528, fsubs(f64::from(field_b4), f64::from(field_51c)));
    write_f32(this + 0x524, fsubs(f64::from(field_b0), f64::from(field_518)));
    write_f32(this + 0x520, fsubs(f64::from(field_ac), f64::from(field_514)));
    write_f32(stack + 8, fsubs(f64::from(field_b4), f64::from(field_51c)));
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(field_518)));
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(field_514)));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80755CD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80755cd0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80756050` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80756050(this: usize) {
    let global = read_f32(platform::rel(0x807C_E920usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80756070` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80756070() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80756080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80756080() {
}

/// Stores 5 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80756090` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_e8_80756090(this: usize) {
    let global = read_f32(platform::rel(0x807C_E920usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x544, global);
    write_u32(this + 0x554, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807560C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807560c0() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80756130` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80756130(this: usize) {
    let global = read_f32(platform::rel(0x807C_E920usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x544, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80756150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80756150() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807561C0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_807561c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x430), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807565E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807565e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80756670` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80756670(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807567F0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807567f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807569D0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_801c0bd0_807569d0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E9A8usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x14, global);
    write_f32(stack + 0x18, global);
    write_f32(stack + 0x1C, global);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, platform::rel(0x807D_0000u32), field_102, field_100, field_ac, field_b0, field_b4);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x47C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x47C) as u32, (stack + 0x14) as u32);
    call2(0x8016_A1A0, (this + 0x47C) as u32, 0);
    let object_47c = read_u32(this + 0x47C) as usize;
    let method = read_u32(object_47c + 0x14) as usize;
    call1(method, (this + 0x47C) as u32);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80756AC0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80756ac0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x524));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80757300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80757300() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80757310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80757310() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80757730` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_8007f810_80757730(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x4F8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x4BC) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x4BC), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x47C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x45C), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3.wrapping_add(0x3D0) != 0 {
                call2(0x800D_AE00, arg3.wrapping_add(0x3D0), 0);
            }
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807577F0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_807577f0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_3B48usize));
    let global_2 = read_u32(platform::rel(0x8081_3B54usize));
    let global_3 = read_u32(platform::rel(0x8081_3B4Cusize));
    let global_4 = read_u32(platform::rel(0x8081_3B50usize));
    let global_5 = read_u32(platform::rel(0x8081_3B58usize));
    let global_6 = read_u32(platform::rel(0x8081_3B5Cusize));
    let global_7 = read_u32(platform::rel(0x8081_3B60usize));
    let global_8 = read_u32(platform::rel(0x8081_3B64usize));
    let global_9 = read_u32(platform::rel(0x8081_3B68usize));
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
    method_call(platform::rel(0x8083_2280u32), platform::rel(0x8081_3B6Cu32), platform::rel(0x8081_3B60u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_2280usize), platform::rel(0x8081_3B8Cu32));
    write_u32(platform::rel(0x8083_228Cusize), local_20);
    write_u32(platform::rel(0x8083_2290usize), local_24);
    write_u32(platform::rel(0x8083_2294usize), local_28);
    write_u32(platform::rel(0x8083_2298usize), local_14);
    write_u32(platform::rel(0x8083_229Cusize), local_18);
    write_u32(platform::rel(0x8083_22A0usize), local_1c);
    write_u32(platform::rel(0x8083_22A4usize), local_8);
    write_u32(platform::rel(0x8083_22A8usize), local_c);
    write_u32(platform::rel(0x8083_22ACusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_2280u32), platform::rel(0x8075_7900u32), platform::rel(0x8083_2270u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80757960` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80757960(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807579F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807579f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80757C30` (`d_basesNP`), 124 bytes.
pub unsafe fn destroy_80757c30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x806A_B8E0u32), 8, 6);
                call2(0x8019_7380, arg3, 0);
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
/// - Address: `0x80757CB0` (`d_basesNP`), 128 bytes.
pub unsafe fn destroy_80757cb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3 != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x806A_B8E0u32), 8, 6);
                    call2(0x8019_7380, arg3, 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80757E80` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_802d7b20_80757e80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x26C) != 0 {
            if arg3.wrapping_add(0x26C) != 0 {
                call2(0x802D_7B20, arg3.wrapping_add(0x26C), 0);
            }
        }
        if arg3.wrapping_add(0x168) != 0 {
            if arg3.wrapping_add(0x168) != 0 {
                if arg3.wrapping_add(0x168) != 0 {
                    if arg3.wrapping_add(0x168) != 0 {
                        call4(0x802D_CA98, arg3.wrapping_add(0x1DC), platform::rel(0x806A_B8E0u32), 8, 6);
                        call2(0x8019_7380, arg3.wrapping_add(0x168), 0);
                    }
                }
            }
        }
        if arg3.wrapping_add(0x12C) != 0 {
            if arg3.wrapping_add(0x12C) != 0 {
                if arg3.wrapping_add(0x144) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x144), 0);
                }
            }
        }
        call2(0x8006_C7F0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80757F50` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_80758310_80757f50(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_EA58usize));
    let global_2 = read_f32(platform::rel(0x807C_EA5Cusize));
    let global_3 = read_f32(platform::rel(0x807C_EA60usize));
    write_f32(this + 0xAC, global_2);
    write_f32(this + 0xB0, global_3);
    write_f32(this + 0xB4, global_2);
    write_f32(this + 0x220, global);
    write_f32(this + 0x224, global);
    write_f32(this + 0x228, global);
    let method_call = platform::guest_fn!(platform::rel(0x8075_8310usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, global_3, global_2);
    let global_4 = read_f32(platform::rel(0x807C_EA5Cusize));
    write_u8(this + 0x261, 0);
    write_u32(this + 0x240, 0);
    write_u8(this + 0x262, 0);
    write_u8(this + 0x263, 0);
    write_u8(this + 0x260, 1);
    write_u8(this + 0x265, 0);
    write_u8(this + 0x266, 0);
    write_u8(this + 0x267, 0);
    write_u8(this + 0x269, 0);
    write_u8(this + 0x26A, 0);
    write_f32(this + 0x25C, global_4);
    call2(platform::rel(0x8075_8010usize), this as u32, 0);
    let field_4 = read_u32(this + 4);
    let field_128 = read_u32(this + 0x128);
    write_u32(this + 0x248, field_4 & 0xF);
    call1(0x800D_7020, field_128);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80758150` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80758150(arg3: u32) -> u32 {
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80758190` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_800d6e90_80758190(this: usize) -> u32 {
    let field_264 = u32::from(read_u8(this + 0x264));
    if field_264 == 0 {
        let field_261 = u32::from(read_u8(this + 0x261));
        if field_261 != 0 {
            let field_269 = u32::from(read_u8(this + 0x269));
            if field_269 != 0 {
                let object_12c = read_u32(this + 0x12C) as usize;
                let method_2 = read_u32(object_12c + 0x28) as usize;
                let result = call1(method_2, (this + 0x12C) as u32);
                let vtable = read_u32(result as usize) as usize;
                let method = read_u32(vtable + 0x14) as usize;
                let result_2 = call2(method, result, platform::rel(0x8083_22C0u32));
                if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
                    let object_12c_2 = read_u32(this + 0x12C) as usize;
                    let method_3 = read_u32(object_12c_2 + 0x18) as usize;
                    call2(method_3, (this + 0x12C) as u32, platform::rel(0x8083_2540u32));
                }
            }
            let object_12c_3 = read_u32(this + 0x12C) as usize;
            let method_4 = read_u32(object_12c_3 + 0x10) as usize;
            call1(method_4, (this + 0x12C) as u32);
            let field_128 = read_u32(this + 0x128);
            call1(0x800D_6E90, field_128);
            call1(platform::rel(0x8075_8010usize), this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80758260` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80758260(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80758270` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80758270(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80758280` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80758280(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x800D7020`.
///
/// # Original (untabled)
/// - Address: `0x80758290` (`d_basesNP`), 24 bytes.
pub unsafe fn call_800d7020_80758290(this: usize) -> u32 {
    let field_261 = u32::from(read_u8(this + 0x261));
    if field_261 == 0 {
        return this as u32;
    }
    let field_128 = read_u32(this + 0x128);
    let result = call1(0x800D_7020, field_128);
    result
}

/// Calls the virtual method in slot `+0x8`.
///
/// # Original (untabled)
/// - Address: `0x807582B0` (`d_basesNP`), 88 bytes.
pub unsafe fn call_slot_8_807582b0(this: usize) -> u32 {
    let object_128 = read_u32(this + 0x128) as usize;
    if (object_128 as u32) != 0 {
        let vtable = read_u32(object_128) as usize;
        let method = read_u32(vtable + 8) as usize;
        call2(method, object_128 as u32, 1);
    }
    write_u32(this + 0x128, 0);
    1
}

/// Writes fixed values, starting at `+0x244`.
///
/// # Original (untabled)
/// - Address: `0x807586C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_244_807586c0(this: usize) {
    write_u32(this + 0x244, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80758860` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80758860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80758870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80758870() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80758A50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80758a50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80758A60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80758a60() {
}

/// Writes fixed values, starting at `+0x267`.
///
/// # Original (untabled)
/// - Address: `0x80758B30` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_267_80758b30(this: usize) {
    write_u8(this + 0x267, 0);
    write_u8(this + 0x266, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80758B40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80758b40() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80758B50` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_virtual_80758b50(this: usize) -> u32 {
    let field_267 = u32::from(read_u8(this + 0x267));
    let global = read_u32(0x8042_9F50);
    let field_248 = read_u32(this + 0x248);
    if field_267 != 0 {
        if field_248 == 0 {
            let object_4 = read_u32(((global.wrapping_add(field_248 << 2)).wrapping_add(4)) as usize) as usize;
            let field_14 = read_u32(object_4 + 0x14);
            if field_14 & 8 != 0 {
                write_u32(this + 0x244, 1);
                let object_12c = read_u32(this + 0x12C) as usize;
                let method = read_u32(object_12c + 0x18) as usize;
                let result = call2(method, (this + 0x12C) as u32, platform::rel(0x8083_2480u32));
                return result;
            }
            if field_14 & 4 != 0 {
                write_u32(this + 0x244, 2);
                let object_12c_2 = read_u32(this + 0x12C) as usize;
                let method_4 = read_u32(object_12c_2 + 0x18) as usize;
                let result_2 = call2(method_4, (this + 0x12C) as u32, platform::rel(0x8083_2480u32));
                return result_2;
            }
        }
    }
    let field_240 = read_u32(this + 0x240);
    let chosen: u32;
    if field_240 == 2 {
        chosen = 0u32.wrapping_sub(0x3000) as i16 as u32;
    } else {
        chosen = 0x3000;
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(chosen) as u16);
    if (chosen as i32) >= 0 {
        if ((field_102.wrapping_add(chosen) as i16 as u32) as i32) >= 0 {
            write_u16(this + 0x102, 0);
            let object_12c_3 = read_u32(this + 0x12C) as usize;
            let method_3 = read_u32(object_12c_3 + 0x18) as usize;
            let result_3 = call2(method_3, (this + 0x12C) as u32, platform::rel(0x8083_2300u32));
            return result_3;
        }
        return this as u32;
    }
    if ((field_102.wrapping_add(chosen) as i16 as u32) as i32) > 0 {
        return this as u32;
    }
    write_u16(this + 0x102, 0);
    let object_12c_4 = read_u32(this + 0x12C) as usize;
    let method_2 = read_u32(object_12c_4 + 0x18) as usize;
    let result_4 = call2(method_2, (this + 0x12C) as u32, platform::rel(0x8083_2300u32));
    result_4
}

/// Stores 2 fields, starting at `+0x263`.
///
/// # Original (untabled)
/// - Address: `0x80758C40` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_263_80758c40(this: usize) {
    let global = read_f32(platform::rel(0x807C_EA5Cusize));
    write_u8(this + 0x263, 0);
    write_f32(this + 0x24C, global);
}

/// Calls `0x80759790`.
///
/// # Original (untabled)
/// - Address: `0x80758E60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80759790_80758e60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8075_9790usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x5C`.
///
/// # Original (untabled)
/// - Address: `0x80759120` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_5c_80759120(this: usize) -> u32 {
    write_u8(this + 0x268, 0);
    let object_128 = read_u32(this + 0x128) as usize;
    let global = read_f32(platform::rel(0x807C_EA5Cusize));
    let object_4 = read_u32(object_128 + 4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_EA90usize));
    let vtable = read_u32(object_4) as usize;
    let method = read_u32(vtable + 0x5C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    let result = method_call(object_4 as u32, 0, global_2, global, global);
    result
}

/// Stores to `+0x24C`.
///
/// # Original (untabled)
/// - Address: `0x80759160` (`d_basesNP`), 28 bytes.
pub unsafe fn set_24c_80759160(this: usize) {
    let field_4 = read_u32(this + 4);
    let field_7f831528 = read_f32(((field_4.rotate_left(2) & 0x3C).wrapping_add(platform::rel(0x807C_EAD8u32))) as usize);
    write_f32(this + 0x24C, field_7f831528);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80759420` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80759420() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807595C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807595c0() {
}

/// Calls the virtual method in slot `+0x5C`.
///
/// # Original (untabled)
/// - Address: `0x807595D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_5c_807595d0(this: usize) -> u32 {
    let object_128 = read_u32(this + 0x128) as usize;
    let global = read_f32(platform::rel(0x807C_EA5Cusize));
    let object_4 = read_u32(object_128 + 4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_EA58usize));
    let vtable = read_u32(object_4) as usize;
    let method = read_u32(vtable + 0x5C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    let result = method_call(object_4 as u32, 6, global_2, global, global);
    result
}

/// Calls the virtual method in slot `+0x5C`.
///
/// # Original (untabled)
/// - Address: `0x80759670` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_5c_80759670(this: usize) -> u32 {
    let object_128 = read_u32(this + 0x128) as usize;
    let global = read_f32(platform::rel(0x807C_EA5Cusize));
    let object_4 = read_u32(object_128 + 4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_EA58usize));
    let vtable = read_u32(object_4) as usize;
    let method = read_u32(vtable + 0x5C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    let result = method_call(object_4 as u32, 7, global_2, global, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807596A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807596a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80759760` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80759760() {
}

/// Returns 7.
///
/// # Original (untabled)
/// - Address: `0x80759A50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_7_80759a50() -> u32 {
    7
}

/// Calls `0x8019A0A0`.
///
/// # Original (untabled)
/// - Address: `0x80759A60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8019a0a0_80759a60(arg3: u32) -> u32 {
    let result = call1(0x8019_A0A0, arg3);
    result
}

/// Calls `0x8019A310`.
///
/// # Original (untabled)
/// - Address: `0x80759A70` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8019a310_80759a70(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_A310, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Calls `0x80199FB0`.
///
/// # Original (untabled)
/// - Address: `0x80759A80` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80199fb0_80759a80(arg3: u32) -> u32 {
    let result = call1(0x8019_9FB0, arg3);
    result
}

/// Calls `0x8019A1F0`.
///
/// # Original (untabled)
/// - Address: `0x80759A90` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8019a1f0_80759a90(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_A1F0, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80759AA0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80759aa0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80759B00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80759b00(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80759B10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80759b10(this: usize) -> u32 {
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
/// - Address: `0x80759B30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80759b30(this: usize) -> u32 {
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
/// - Address: `0x80759B50` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80759b50(this: usize) -> u32 {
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
/// - Address: `0x80759B70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80759b70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80759B80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80759b80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80759B90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80759b90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80759BA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80759ba0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80759BB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80759bb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80759BC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80759bc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80759BD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80759bd0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075A600` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8075a600(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8075A690` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075a690() -> u32 {
    let result = call1(0x8016_28C0, 0x1F4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_A6C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075A740` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_8075a740(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1B4), platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_A340, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8075A860` (`d_basesNP`), 252 bytes.
pub unsafe fn run_member_8075a860(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_2, field_164);
    } else {
        let field_1f0 = read_u32(this + 0x1F0);
        let (member, receiver) =
            ptmf_scall_target(this, Descriptor::new(field_1f0.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EB74u32)) as usize));
        call2(member, receiver as u32, platform::rel(0x807C_EB74u32));
    }
    let global = read_u32(0x8042_A18C);
    let global_2 = read_u32(platform::rel(0x8081_42A8usize));
    let result_5 = call3(0x8010_0530, global, global_2, 0);
    if result_5 != 0 {
        let field_8 = read_u32(result_5.wrapping_add(8) as usize);
        let chosen: u32;
        if field_8 != 0 {
            chosen = result_5.wrapping_add(field_8);
        } else {
            chosen = 0;
        }
        call3(0x8010_06E0, global, chosen, (this + 0xAC) as u32);
    }
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method_2 = read_u32(object_1a8 + 0x1C) as usize;
    call1(method_2, (this + 0x1A8) as u32);
    call1(platform::rel(0x8075_AA50usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8075A960` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8075a960(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075A990` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075a990() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075ABF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075abf0() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x8075AC00` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_8075ac00(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let result = call1(0x800F_60E0, this as u32);
        if result == 0 {
            write_u8(this + 0x139, 1);
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Writes fixed values, starting at `+0x139`.
///
/// # Original (untabled)
/// - Address: `0x8075AC50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_139_8075ac50(this: usize) {
    write_u8(this + 0x139, 1);
}

/// Writes fixed values, starting at `+0x139`.
///
/// # Original (untabled)
/// - Address: `0x8075AC60` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_139_8075ac60(this: usize) {
    write_u8(this + 0x139, 0);
}

/// Reads the field at `+0x139`.
///
/// # Original (untabled)
/// - Address: `0x8075AC70` (`d_basesNP`), 8 bytes.
pub unsafe fn get_139_8075ac70(this: usize) -> u32 {
    let field_139 = u32::from(read_u8(this + 0x139));
    field_139
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8075AC80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8075ac80() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075AC90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075ac90() {
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x8075ACA0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_8075aca0() -> u32 {
    2
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075ACB0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075acb0() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075ACC0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8075acc0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EB88usize));
    let global_2 = read_f32(platform::rel(0x807C_EB8Cusize));
    let global_3 = read_f32(platform::rel(0x807C_EB90usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_42C8usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_42D4usize), global);
    write_f32(platform::rel(0x8081_42D8usize), global_2);
    write_f32(platform::rel(0x8081_42DCusize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_AD50u32), platform::rel(0x8083_25C0u32), platform::rel(0x8081_42BCu32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_25CCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075AD50` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075ad50() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_42BCu32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075AD70` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075ad70() -> u32 {
    let result = call1(0x8016_28C0, 0x7B0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_ADA0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075AE60` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_801676a0_8075ae60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x77C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x744) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x744), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x704), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x6E8), 0xFFFF_FFFF);
        call2(0x800F_74A0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075AF60` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_801015e0_8075af60(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let object_77c = read_u32(this + 0x77C) as usize;
    let method = read_u32(object_77c + 0x14) as usize;
    call1(method, (this + 0x77C) as u32);
    let object_704 = read_u32(this + 0x704) as usize;
    let method_3 = read_u32(object_704 + 0x1C) as usize;
    call1(method_3, (this + 0x704) as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_2 + 0xC8) as usize;
    call1(method_4, this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8075B000` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8075b000(this: usize) -> u32 {
    let object_704 = read_u32(this + 0x704) as usize;
    let method = read_u32(object_704 + 0x14) as usize;
    call1(method, (this + 0x704) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075B030` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075b030() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075B200` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_801c0bd0_8075b200(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x18, field_b0);
    write_f32(stack + 0x1C, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_102, field_100, field_ac, field_b0, field_b4);
    let local_18 = u32::from(read_u16(stack + 0x10));
    let local_16 = u32::from(read_u16(stack + 0xE));
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 8, local_18 as u16);
    write_u16(stack + 4, local_16 as u16);
    write_u16(stack, local_14 as u16);
    call5(0x8016_EF50, (this + 0x7C) as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32, local_16);
    call2(0x8016_A170, (this + 0x704) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x704) as u32, (this + 0xDC) as u32);
    let result_5 = call2(0x8016_A1A0, (this + 0x704) as u32, 0);
    result_5
}

/// Reads the field at `+0x7AC`.
///
/// # Original (untabled)
/// - Address: `0x8075B400` (`d_basesNP`), 8 bytes.
pub unsafe fn get_7ac_8075b400(this: usize) -> u32 {
    let field_7ac = read_u32(this + 0x7AC);
    field_7ac
}

/// Reads the field at `+0x6C4`.
///
/// # Original (untabled)
/// - Address: `0x8075B410` (`d_basesNP`), 24 bytes.
pub unsafe fn get_6c4_8075b410(this: usize) -> u32 {
    let field_6c4 = read_u32(this + 0x6C4);
    (4u32.wrapping_sub(field_6c4) | field_6c4.wrapping_sub(4)) >> 31
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b440() {
}

/// Returns 20.
///
/// # Original (untabled)
/// - Address: `0x8075B450` (`d_basesNP`), 8 bytes.
pub unsafe fn return_20_8075b450() -> u32 {
    0x14
}

/// Returns 100.
///
/// # Original (untabled)
/// - Address: `0x8075B460` (`d_basesNP`), 8 bytes.
pub unsafe fn return_100_8075b460() -> u32 {
    0x64
}

/// Returns 50.
///
/// # Original (untabled)
/// - Address: `0x8075B470` (`d_basesNP`), 8 bytes.
pub unsafe fn return_50_8075b470() -> u32 {
    0x32
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075B480` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075b480() -> u32 {
    1
}

/// Calls `0x800F8B80`.
///
/// # Original (untabled)
/// - Address: `0x8075B490` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800f8b80_8075b490(arg3: u32) -> u32 {
    let result = call1(0x800F_8B80, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B4A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b4a0() {
}

/// Returns one of its arguments, adjusted.
///
/// # Original (untabled)
/// - Address: `0x8075B4B0` (`d_basesNP`), 8 bytes.
pub unsafe fn pass_through_8075b4b0(_arg3: u32, arg4: u32) -> u32 {
    arg4
}

/// Reads the field at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x8075B4C0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_4_8075b4c0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    (field_4 >> 4) & 0xF
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B4D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b4d0() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8075B4E0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8075b4e0() -> f32 {
    let global = read_f32(platform::rel(0x807C_EBA0usize));
    global
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8075B4F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8075b4f0() -> u32 {
    0
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x8075B500` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_4_8075b500(this: usize) -> f32 {
    let global = read_f32(0x8037_7DC8);
    let global_2 = read_f32(0x8037_7DD0);
    let global_3 = read_f32(0x8037_7DCC);
    write_f32(this + 4, global_3);
    write_f32(this, global);
    write_f32(this + 8, global_2);
    global_3
}

/// Stores 3 fields, starting at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x8075B530` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_4_8075b530(this: usize, arg4: usize, value1: f32) {
    let field_ac = read_f32(arg4 + 0xAC);
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_b0 = read_f32(arg4 + 0xB0);
    write_f32(this + 4, field_b0);
    write_f32(this, fadds(f64::from(field_ac), f64::from(value1)));
    write_f32(this + 8, field_b4);
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075B550` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075b550() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b560() {
}

/// Calls the virtual method in slot `+0x90`.
///
/// # Original (untabled)
/// - Address: `0x8075B570` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_90_8075b570(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x90) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x8C`.
///
/// # Original (untabled)
/// - Address: `0x8075B580` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_8c_8075b580(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x8C) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B590` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b590() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8075B5A0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8075b5a0() -> f32 {
    let global = read_f32(platform::rel(0x807C_EB9Cusize));
    global
}

/// Returns 3.
///
/// # Original (untabled)
/// - Address: `0x8075B5B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_3_8075b5b0() -> u32 {
    3
}

/// Calls the virtual method in slot `+0x70`.
///
/// # Original (untabled)
/// - Address: `0x8075B5C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_70_8075b5c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x70) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075B5D0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8075b5d0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EBA8usize));
    let global_2 = read_f32(platform::rel(0x807C_EBACusize));
    let global_3 = read_f32(platform::rel(0x807C_EBB0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_43A4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_43B0usize), global);
    write_f32(platform::rel(0x8081_43B4usize), global_2);
    write_f32(platform::rel(0x8081_43B8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_B660u32), platform::rel(0x8083_25D0u32), platform::rel(0x8081_4398u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_25DCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075B660` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075b660() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4398u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075B680` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075b680() -> u32 {
    let result = call1(0x8016_28C0, 0x1B0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_B6B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075B700` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_80069060_8075b700(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
            call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
            call2(0x800F_2770, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075B790` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8075be90_8075b790(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if field_4 & 0xFF == 1 {
        call3(platform::rel(0x8075_BE90usize), this as u32, 0, 0);
    } else {
        call3(platform::rel(0x8075_BE90usize), this as u32, 1, 1);
        call1(platform::rel(0x8075_B8D0usize), this as u32);
    }
    call5(0x800F_2A00, 0x2AE, this as u32, 0, 0, 0);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8075B810` (`d_basesNP`), 128 bytes.
pub unsafe fn run_member_8075b810(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_1a8 = read_u32(this + 0x1A8);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_1a8.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EBD8u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_EBD8u32));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075B890` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075b890() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075B8A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075b8a0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075B8C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075b8c0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075C230` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075c230() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075C240` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8075c240() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EC08usize));
    let global_2 = read_f32(platform::rel(0x807C_EC0Cusize));
    let global_3 = read_f32(platform::rel(0x807C_EC10usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_453Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_4548usize), global);
    write_f32(platform::rel(0x8081_454Cusize), global_2);
    write_f32(platform::rel(0x8081_4550usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_C2D0u32), platform::rel(0x8083_25E0u32), platform::rel(0x8081_4530u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_25ECusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075C2D0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075c2d0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4530u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075C2F0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075c2f0() -> u32 {
    let result = call1(0x8016_28C0, 0x1F0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_C320usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075C490` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_8075c6f0_8075c490(this: usize) -> u32 {
    call1(platform::rel(0x8075_C6F0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EC1Cusize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8075_C930usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8075_C9E0usize), this as u32);
    let result_4 = call1(0x802B_9210, 0x1C);
    if result_4 != 0 {
        write_u32(result_4 as usize, 0x8032_14B0);
        write_u32(result_4.wrapping_add(4) as usize, 0);
        write_u32(result_4.wrapping_add(8) as usize, 0);
        write_u8(result_4.wrapping_add(0xC) as usize, 0);
        write_u8(result_4.wrapping_add(0xD) as usize, 0);
        write_u8(result_4.wrapping_add(0xE) as usize, 0);
        write_u32(result_4.wrapping_add(0x18) as usize, 0);
    }
    write_u32(this + 0x1EC, result_4);
    let global_2 = read_u16(platform::rel(0x807C_EC18usize)) as i16 as u32;
    write_u32(result_4.wrapping_add(0x18) as usize, platform::rel(0x807C_EC18u32));
    let global_3 = read_u16(platform::rel(0x807C_EC1Ausize)) as i16 as u32;
    write_u32(result_4.wrapping_add(4) as usize, global_2.wrapping_sub(1));
    write_u32(result_4.wrapping_add(8) as usize, global_3);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8075C6B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8075c6b0(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075C6E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075c6e0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075CA50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075ca50() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x8075CA60` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_8075ca60(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let result = call1(0x800F_60E0, this as u32);
        if result == 0 {
            write_u8(this + 0x139, 1);
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075CAB0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8075cab0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EC38usize));
    let global_2 = read_f32(platform::rel(0x807C_EC3Cusize));
    let global_3 = read_f32(platform::rel(0x807C_EC40usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_4608usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_4614usize), global);
    write_f32(platform::rel(0x8081_4618usize), global_2);
    write_f32(platform::rel(0x8081_461Cusize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_CB40u32), platform::rel(0x8083_25F0u32), platform::rel(0x8081_45FCu32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_25FCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075CB40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075cb40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_45FCu32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075CB60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075cb60() -> u32 {
    let result = call1(0x8016_28C0, 0x898);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_CB90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8075CC70` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8075cc70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075CD90` (`d_basesNP`), 284 bytes.
pub unsafe fn step_through_802dca98_8075cd90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_3b4 = read_u32(this + 0x3B4) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_4A40u32));
        if (object_3b4 as u32) != 0 {
            if (object_3b4 as u32) != 0 {
                let vtable = read_u32(object_3b4) as usize;
                let method = read_u32(vtable + 8) as usize;
                call2(method, object_3b4 as u32, 1);
            }
        }
        call4(0x802D_CA98, (this + 0x3B8) as u32, platform::rel(0x8075_CD20u32), 0x7C, 0xA);
        call4(0x802D_CA98, (this + 0x314) as u32, 0x8016_76A0, 0x2C, 3);
        call4(0x802D_CA98, (this + 0x26C) as u32, platform::rel(0x8064_B270u32), 0x38, 3);
        call4(0x802D_CA98, (this + 0x1AC) as u32, 0x8016_9D20, 0x40, 3);
        call2(0x8006_9060, (this + 0x190) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8016_A340, (this + 0x158) as u32, 0xFFFF_FFFF);
            call2(0x8016_A780, (this + 0x13C) as u32, 0xFFFF_FFFF);
            call2(0x800F_2770, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8075CEB0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8075ceb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8075D0E0` (`d_basesNP`), 348 bytes.
pub unsafe fn run_member_8075d0e0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_2, field_164);
    }
    let result_4 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_4 != 0 {
        let result_5 = call1(0x8010_15E0, pointer as u32);
        if result_5 == 0x38 {
            let global = read_f32(platform::rel(0x8081_47A8usize));
            let global_2 = read_f32(platform::rel(0x8081_47ACusize));
            let method_call = platform::guest_fn!(0x800F_C5C0, fn(u32, u32, f32, f32) -> u32);
            method_call(platform::rel(0x8083_2618u32), platform::rel(0x8081_4798u32), global, global_2);
            let result_7 = call1(0x8010_15E0, pointer as u32);
            if result_7 != 0x4D {
                let result_8 = call1(0x8010_15E0, pointer as u32);
                if result_8 != 0x4C {
                    let field_398 = read_u32(this + 0x398);
                    let (member, receiver) =
                        ptmf_scall_target(this, Descriptor::new(field_398.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EC58u32)) as usize));
                    call2(member, receiver as u32, platform::rel(0x807C_EC58u32));
                }
            }
            let field_3ac = u32::from(read_u8(this + 0x3AC));
            if field_3ac != 0 {
                let result_10 = call1(0x8010_15E0, pointer as u32);
                if result_10 != 0x56 {
                    let field_3b4 = read_u32(this + 0x3B4);
                    call1(0x8010_37C0, field_3b4);
                }
            }
            let result_12 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
            if result_12 != 0 {
                let result_13 = call1(0x8010_15E0, pointer as u32);
                if result_13 != 0x38 {
                    call1(platform::rel(0x8075_D5C0usize), this as u32);
                    return 1;
                }
            }
            call1(platform::rel(0x8075_E530usize), this as u32);
            call1(platform::rel(0x8075_D5C0usize), this as u32);
            return 1;
        }
    }
    let result_17 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_17 != 0 {
        let field_398_2 = read_u32(this + 0x398);
        if field_398_2 != 2 {
            let field_3ac_2 = u32::from(read_u8(this + 0x3AC));
            if field_3ac_2 != 0 {
                let result_18 = call1(0x8010_15E0, pointer as u32);
                if result_18 != 0x56 {
                    let field_3b4_2 = read_u32(this + 0x3B4);
                    call1(0x8010_37C0, field_3b4_2);
                }
            }
            let result_20 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
            if result_20 != 0 {
                let result_21 = call1(0x8010_15E0, pointer as u32);
                if result_21 != 0x38 {
                    call1(platform::rel(0x8075_D5C0usize), this as u32);
                    return 1;
                }
            }
            call1(platform::rel(0x8075_E530usize), this as u32);
            call1(platform::rel(0x8075_D5C0usize), this as u32);
            return 1;
        }
    }
    let global_3 = read_f32(platform::rel(0x8081_47A8usize));
    let global_4 = read_f32(platform::rel(0x8081_47ACusize));
    let method_call = platform::guest_fn!(0x800F_C5C0, fn(u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x8083_2618u32), platform::rel(0x8081_4798u32), global_3, global_4);
    let result_26 = call1(0x8010_15E0, pointer as u32);
    if result_26 != 0x4D {
        let result_27 = call1(0x8010_15E0, pointer as u32);
        if result_27 != 0x4C {
            let field_398_3 = read_u32(this + 0x398);
            let (member_2, receiver_2) =
                ptmf_scall_target(this, Descriptor::new(field_398_3.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EC58u32)) as usize));
            call2(member_2, receiver_2 as u32, platform::rel(0x807C_EC58u32));
        }
    }
    let field_3ac_3 = u32::from(read_u8(this + 0x3AC));
    if field_3ac_3 != 0 {
        let result_29 = call1(0x8010_15E0, pointer as u32);
        if result_29 != 0x56 {
            let field_3b4_3 = read_u32(this + 0x3B4);
            call1(0x8010_37C0, field_3b4_3);
        }
    }
    let result_31 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_31 != 0 {
        let result_32 = call1(0x8010_15E0, pointer as u32);
        if result_32 != 0x38 {
            call1(platform::rel(0x8075_D5C0usize), this as u32);
            return 1;
        }
    }
    call1(platform::rel(0x8075_E530usize), this as u32);
    call1(platform::rel(0x8075_D5C0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075D2F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075d2f0() -> u32 {
    1
}

/// Calls `0x8075DC40`.
///
/// # Original (untabled)
/// - Address: `0x8075DA10` (`d_basesNP`), 20 bytes.
pub unsafe fn call_8075dc40_8075da10(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if field_4 >> 16 != 0 {
        return this as u32;
    }
    let result = call1(platform::rel(0x8075_DC40usize), this as u32);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075DAF0` (`d_basesNP`), 332 bytes.
pub unsafe fn step_through_800f6ab0_8075daf0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if field_4 >> 16 == 2 {
        let result = call1(0x800F_6AB0, this as u32);
        let chosen_2: u32;
        if result != 0 {
            let field_bc = read_f32(this + 0xBC);
            let global = read_f32(platform::rel(0x8081_4798usize));
            let chosen_3: u32;
            if field_bc > global {
                let field_b0 = read_f32(this + 0xB0);
                let chosen_4: u32;
                if field_b0 <= global {
                    let global_2 = read_u32(0x8042_A26C);
                    let method_call = platform::guest_fn!(0x8010_3390, fn(u32, u32, u32, u32, u32, f32) -> u32);
                    method_call(global_2, 0x11, (this + 0xAC) as u32, 0, 0, global);
                    let global_3 = read_u32(0x8042_A27C);
                    let result_3 = call4(0x8010_5240, global_3, 0x5F, (this + 0xAC) as u32, 1);
                    chosen_4 = result_3;
                } else {
                    chosen_4 = platform::rel(0x8081_0000u32);
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = platform::rel(0x8081_0000u32);
            }
            write_u8(this + 0x124, 0);
            chosen_2 = chosen_3;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let field_4_2 = read_u32(this + 4);
    let chosen_5: u32;
    if field_4_2 >> 16 == 1 {
        let global_4 = read_u32(0x8042_A1AC);
        let result_4 = call1(0x8010_15E0, global_4);
        let chosen_6: u32;
        if result_4 != 0xA2 {
            let field_39c = read_u32(this + 0x39C);
            let chosen_7: u32;
            if (field_39c as i32) > 0 {
                write_u32(this + 0x39C, field_39c.wrapping_sub(1));
                chosen_7 = field_39c;
            } else {
                let chosen_8: u32;
                if field_39c == 0 {
                    let global_5 = read_u32(0x8042_A27C);
                    call4(0x8010_5240, global_5, 0x56, (this + 0xAC) as u32, 1);
                    let global_6 = read_u32(0x8042_A26C);
                    call5(0x8010_3390, global_6, 0x15, (this + 0xAC) as u32, 0, (this + 0xDC) as u32);
                    let global_7 = read_u32(0x8042_A26C);
                    call5(0x8010_3390, global_7, 0x16, (this + 0xAC) as u32, 0, (this + 0xDC) as u32);
                    let field_39c_2 = read_u32(this + 0x39C);
                    write_u8(this + 0x124, 0);
                    write_u32(this + 0x39C, field_39c_2.wrapping_sub(1));
                    chosen_8 = field_39c_2;
                } else {
                    chosen_8 = field_39c;
                }
                chosen_7 = chosen_8;
            }
            chosen_6 = chosen_7;
        } else {
            chosen_6 = result_4;
        }
        chosen_5 = chosen_6;
    } else {
        chosen_5 = chosen;
    }
    chosen_5
}

/// Calls `0x8075DC40`.
///
/// # Original (untabled)
/// - Address: `0x8075DF60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8075dc40_8075df60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8075_DC40usize), arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075E310` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_801038f0_8075e310(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x64) as usize;
        let result = call1(method_2, this as u32);
        let chosen_2: u32;
        if result == 0 {
            let chosen_3: u32;
            if arg5 != 0 {
                let chosen_4: u32;
                if arg4 == 0x56 {
                    let field_3ac = u32::from(read_u8(this + 0x3AC));
                    let chosen_5: u32;
                    if field_3ac != 0 {
                        let field_3b4 = read_u32(this + 0x3B4);
                        let global = read_f32(platform::rel(0x807C_EC4Cusize));
                        let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, f32) -> u32);
                        method_call(field_3b4, 1, 0xFFFF_FFFF, global);
                        let global_2 = read_u32(0x8042_A27C);
                        let result_3 = call4(0x8010_5240, global_2, 0x64, (this + 0xAC) as u32, 1);
                        chosen_5 = result_3;
                    } else {
                        chosen_5 = result;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = result;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = result;
            }
            let chosen_6: u32;
            if arg4 == 0x56 {
                let field_3ac_2 = u32::from(read_u8(this + 0x3AC));
                if field_3ac_2 != 0 {
                    let field_3b4_2 = read_u32(this + 0x3B4);
                    let result_4 = call1(0x8010_37C0, field_3b4_2);
                    if result_4 == 0 {
                        return result_4;
                    }
                    let field_3b4_3 = read_u32(this + 0x3B4);
                    let global_3 = read_f32(platform::rel(0x807C_EC4Cusize));
                    let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, f32) -> u32);
                    method_call(field_3b4_3, 0, 0xFFFF_FFFF, global_3);
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60_2 + 0x68) as usize;
                    let result_6 = call1(method_3, this as u32);
                    return result_6;
                }
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60_3 + 0x68) as usize;
                let result_7 = call1(method, this as u32);
                chosen_6 = result_7;
            } else {
                write_u8(this + 0x139, 1);
                chosen_6 = chosen_3;
            }
            chosen_2 = chosen_6;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075E5E0` (`d_basesNP`), 716 bytes.
pub unsafe fn call_80600160_8075e5e0() -> u32 {
    // The original's frame of 0x110 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 66]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_ECBCusize));
    let global_3 = read_f32(platform::rel(0x807C_ECC0usize));
    let global_4 = read_f32(platform::rel(0x807C_ECC4usize));
    write_u32(platform::rel(0x8081_4774usize), global);
    write_f32(stack + 0xF0, global_2);
    write_f32(stack + 0xF4, global_3);
    write_f32(stack + 0xF8, global_4);
    write_f32(platform::rel(0x8081_4780usize), global_2);
    write_f32(platform::rel(0x8081_4784usize), global_3);
    write_f32(platform::rel(0x8081_4788usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_E8B0u32), platform::rel(0x8083_2600u32), platform::rel(0x8081_4768u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2630usize)));
    let global_6 = read_f32(0x8037_7DC8);
    let global_7 = read_u32(0x8042_CF84);
    let global_8 = read_f32(0x8037_7DD0);
    let global_9 = read_f32(0x8037_7DCC);
    write_u32(platform::rel(0x8083_260Cusize), global_7);
    write_f32(platform::rel(0x8083_2618usize), global_6);
    write_f32(platform::rel(0x8083_261Cusize), global_9);
    write_f32(platform::rel(0x8083_2620usize), global_8);
    write_f32(platform::rel(0x8083_2624usize), global_6);
    write_f32(platform::rel(0x8083_2628usize), global_9);
    write_f32(platform::rel(0x8083_262Cusize), global_8);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_10 = read_f32(platform::rel(0x807C_EC4Cusize));
        let global_11 = read_f32(platform::rel(0x807C_ECC8usize));
        let global_12 = read_f32(platform::rel(0x807C_ECCCusize));
        write_f32(stack + 0xE4, global_10);
        write_f32(stack + 0xE8, global_10);
        write_f32(stack + 0xEC, global_11);
        write_f32(platform::rel(0x8081_47F4usize), global_10);
        write_f32(platform::rel(0x8081_47F8usize), global_10);
        write_f32(platform::rel(0x8081_47FCusize), global_11);
        write_f32(stack + 0xD8, global_10);
        write_f32(stack + 0xDC, global_10);
        write_f32(stack + 0xE0, global_12);
        write_f32(platform::rel(0x8081_4800usize), global_10);
        write_f32(platform::rel(0x8081_4804usize), global_10);
        write_f32(platform::rel(0x8081_4808usize), global_12);
        write_f32(stack + 0xCC, global_10);
        write_f32(stack + 0xD0, global_10);
        write_f32(stack + 0xD4, global_11);
        write_f32(platform::rel(0x8081_4820usize), global_10);
        write_f32(platform::rel(0x8081_4824usize), global_10);
        write_f32(platform::rel(0x8081_4828usize), global_11);
        write_f32(stack + 0xC0, global_10);
        write_f32(stack + 0xC4, global_10);
        write_f32(stack + 0xC8, global_12);
        write_f32(platform::rel(0x8081_482Cusize), global_10);
        write_f32(platform::rel(0x8081_4830usize), global_10);
        write_f32(platform::rel(0x8081_4834usize), global_12);
        write_f32(stack + 0xB4, global_10);
        write_f32(stack + 0xB8, global_10);
        write_f32(stack + 0xBC, global_11);
        write_f32(platform::rel(0x8081_484Cusize), global_10);
        write_f32(platform::rel(0x8081_4850usize), global_10);
        write_f32(platform::rel(0x8081_4854usize), global_11);
        write_f32(stack + 0xA8, global_10);
        write_f32(stack + 0xAC, global_10);
        write_f32(stack + 0xB0, global_12);
        write_f32(platform::rel(0x8081_4858usize), global_10);
        write_f32(platform::rel(0x8081_485Cusize), global_10);
        write_f32(platform::rel(0x8081_4860usize), global_12);
        write_f32(stack + 0x9C, global_10);
        write_f32(stack + 0xA0, global_10);
        write_f32(stack + 0xA4, global_11);
        write_f32(platform::rel(0x8081_4878usize), global_10);
        write_f32(platform::rel(0x8081_487Cusize), global_10);
        write_f32(platform::rel(0x8081_4880usize), global_11);
        write_f32(stack + 0x90, global_10);
        write_f32(stack + 0x94, global_10);
        write_f32(stack + 0x98, global_12);
        write_f32(platform::rel(0x8081_4884usize), global_10);
        write_f32(platform::rel(0x8081_4888usize), global_10);
        write_f32(platform::rel(0x8081_488Cusize), global_12);
        write_f32(stack + 0x84, global_10);
        write_f32(stack + 0x88, global_10);
        write_f32(stack + 0x8C, global_11);
        write_f32(platform::rel(0x8081_48A4usize), global_10);
        write_f32(platform::rel(0x8081_48A8usize), global_10);
        write_f32(platform::rel(0x8081_48ACusize), global_11);
        write_f32(stack + 0x78, global_10);
        write_f32(stack + 0x7C, global_10);
        write_f32(stack + 0x80, global_12);
        write_f32(platform::rel(0x8081_48B0usize), global_10);
        write_f32(platform::rel(0x8081_48B4usize), global_10);
        write_f32(platform::rel(0x8081_48B8usize), global_12);
        write_f32(stack + 0x6C, global_10);
        write_f32(stack + 0x70, global_10);
        write_f32(stack + 0x74, global_11);
        write_f32(platform::rel(0x8081_48D0usize), global_10);
        write_f32(platform::rel(0x8081_48D4usize), global_10);
        write_f32(platform::rel(0x8081_48D8usize), global_11);
        write_f32(stack + 0x60, global_10);
        write_f32(stack + 0x64, global_10);
        write_f32(stack + 0x68, global_12);
        write_f32(platform::rel(0x8081_48DCusize), global_10);
        write_f32(platform::rel(0x8081_48E0usize), global_10);
        write_f32(platform::rel(0x8081_48E4usize), global_12);
        write_f32(stack + 0x54, global_10);
        write_f32(stack + 0x58, global_10);
        write_f32(stack + 0x5C, global_11);
        write_f32(platform::rel(0x8081_48FCusize), global_10);
        write_f32(platform::rel(0x8081_4900usize), global_10);
        write_f32(platform::rel(0x8081_4904usize), global_11);
        write_f32(stack + 0x48, global_10);
        write_f32(stack + 0x4C, global_10);
        write_f32(stack + 0x50, global_12);
        write_f32(platform::rel(0x8081_4908usize), global_10);
        write_f32(platform::rel(0x8081_490Cusize), global_10);
        write_f32(platform::rel(0x8081_4910usize), global_12);
        write_f32(stack + 0x3C, global_10);
        write_f32(stack + 0x40, global_10);
        write_f32(stack + 0x44, global_11);
        write_f32(platform::rel(0x8081_4928usize), global_10);
        write_f32(platform::rel(0x8081_492Cusize), global_10);
        write_f32(platform::rel(0x8081_4930usize), global_11);
        write_f32(stack + 0x30, global_10);
        write_f32(stack + 0x34, global_10);
        write_f32(stack + 0x38, global_12);
        write_f32(platform::rel(0x8081_4934usize), global_10);
        write_f32(platform::rel(0x8081_4938usize), global_10);
        write_f32(platform::rel(0x8081_493Cusize), global_12);
        write_f32(stack + 0x24, global_10);
        write_f32(stack + 0x28, global_10);
        write_f32(stack + 0x2C, global_11);
        write_f32(platform::rel(0x8081_4954usize), global_10);
        write_f32(platform::rel(0x8081_4958usize), global_10);
        write_f32(platform::rel(0x8081_495Cusize), global_11);
        write_f32(stack + 0x18, global_10);
        write_f32(stack + 0x1C, global_10);
        write_f32(stack + 0x20, global_12);
        write_f32(platform::rel(0x8081_4960usize), global_10);
        write_f32(platform::rel(0x8081_4964usize), global_10);
        write_f32(platform::rel(0x8081_4968usize), global_12);
        write_f32(stack + 0xC, global_10);
        write_f32(stack + 0x10, global_10);
        write_f32(stack + 0x14, global_11);
        write_f32(platform::rel(0x8081_4980usize), global_10);
        write_f32(platform::rel(0x8081_4984usize), global_10);
        write_f32(platform::rel(0x8081_4988usize), global_11);
        write_f32(stack, global_10);
        write_f32(stack + 4, global_10);
        write_f32(stack + 8, global_12);
        write_f32(platform::rel(0x8081_498Cusize), global_10);
        write_f32(platform::rel(0x8081_4990usize), global_10);
        write_f32(platform::rel(0x8081_4994usize), global_12);
        write_u8(platform::rel(0x8083_2630usize), 1);
        chosen = platform::rel(0x8081_4798u32);
    } else {
        chosen = platform::rel(0x8083_2618u32);
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075E8B0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075e8b0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4768u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075E8D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075e8d0() -> u32 {
    let result = call1(0x8016_28C0, 0x1B4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_E900usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075E960` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8016a340_8075e960(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x1A4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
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
/// - Address: `0x8075EA00` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8075eb10_8075ea00(arg3: u32) -> u32 {
    call1(platform::rel(0x8075_EB10usize), arg3);
    call1(platform::rel(0x8075_EB40usize), arg3);
    call1(platform::rel(0x8075_EBF0usize), arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075EB00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075eb00() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x139`.
///
/// # Original (untabled)
/// - Address: `0x8075ECA0` (`d_basesNP`), 84 bytes.
pub unsafe fn reset_139_8075eca0(this: usize, arg4: u32) {
    if arg4 == 0xFFFF_FFFF {
        return;
    }
    if arg4 == 0x1B {
        write_u8(this + 0x139, 1);
        return;
    }
    if arg4 == 0x1C {
        write_u8(this + 0x139, 1);
        return;
    }
    if arg4 == 0x1D {
        write_u8(this + 0x139, 1);
        return;
    }
    write_u8(this + 0x139, 1);
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075ED00` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8075ed00() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_ECD8usize));
    let global_2 = read_f32(platform::rel(0x807C_ECDCusize));
    let global_3 = read_f32(platform::rel(0x807C_ECE0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_4B14usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_4B20usize), global);
    write_f32(platform::rel(0x8081_4B24usize), global_2);
    write_f32(platform::rel(0x8081_4B28usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_ED90u32), platform::rel(0x8083_2638u32), platform::rel(0x8081_4B08u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2644usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075ED90` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075ed90() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4B08u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075EDB0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075edb0() -> u32 {
    let result = call1(0x8016_28C0, 0x2B8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_EDE0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075EE70` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_8075ee70(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1B8), platform::rel(0x8064_B270u32), 0x38, 4);
        call2(0x8016_A340, arg3.wrapping_add(0x1AC), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x18C), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8075EF90` (`d_basesNP`), 176 bytes.
pub unsafe fn run_member_8075ef90(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let field_29c = read_u32(this + 0x29C);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_29c.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_ECECu32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_ECECu32));
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x1C) as usize;
    call1(method, (this + 0x1AC) as u32);
    call1(platform::rel(0x8075_F1C0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8075F070` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8075f070() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8075F580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8075f580() {
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8075FBD0` (`d_basesNP`), 212 bytes.
pub unsafe fn call_80600160_8075fbd0() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_ED18usize));
    let global_3 = read_f32(platform::rel(0x807C_ED1Cusize));
    let global_4 = read_f32(platform::rel(0x807C_ED20usize));
    write_u32(platform::rel(0x8081_4BECusize), global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_4);
    write_f32(platform::rel(0x8081_4BF8usize), global_2);
    write_f32(platform::rel(0x8081_4BFCusize), global_3);
    write_f32(platform::rel(0x8081_4C00usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8075_FCB0u32), platform::rel(0x8083_2648u32), platform::rel(0x8081_4BE0u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2658usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2654usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_ED08usize));
        let global_8 = read_f32(platform::rel(0x807C_ED10usize));
        let global_9 = read_f32(platform::rel(0x807C_ED24usize));
        write_f32(stack, global_7);
        write_f32(stack + 4, global_8);
        write_f32(stack + 8, global_9);
        write_f32(platform::rel(0x8081_4C18usize), global_7);
        write_f32(platform::rel(0x8081_4C1Cusize), global_8);
        write_f32(platform::rel(0x8081_4C20usize), global_9);
        write_u8(platform::rel(0x8083_2658usize), 1);
        chosen = platform::rel(0x8081_4C10u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8075FCB0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8075fcb0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4BE0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8075FCD0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8075fcd0() -> u32 {
    let result = call1(0x8016_28C0, 0x25C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8075_FD00usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075FD80` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_8075fd80(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_258 = read_u32(this + 0x258) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_4EF8u32));
        if (object_258 as u32) != 0 {
            if (object_258 as u32) != 0 {
                let vtable = read_u32(object_258) as usize;
                let method = read_u32(vtable + 8) as usize;
                call2(method, object_258 as u32, 1);
            }
        }
        call4(0x802D_CA98, (this + 0x1B8) as u32, platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_A340, (this + 0x1AC) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x18C) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if (this as u32) != 0 {
                call2(0x8016_A340, (this + 0x158) as u32, 0xFFFF_FFFF);
                call2(0x8016_A780, (this + 0x13C) as u32, 0xFFFF_FFFF);
                call2(0x800F_2770, this as u32, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8075FE70` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_802b9210_8075fe70(this: usize) -> u32 {
    let result = call1(0x802B_9210, 0x1C);
    if result != 0 {
        write_u32(result as usize, 0x8032_14B0);
        write_u32(result.wrapping_add(4) as usize, 0);
        write_u32(result.wrapping_add(8) as usize, 0);
        write_u8(result.wrapping_add(0xC) as usize, 0);
        write_u8(result.wrapping_add(0xD) as usize, 0);
        write_u8(result.wrapping_add(0xE) as usize, 0);
        write_u32(result.wrapping_add(0x18) as usize, 0);
    }
    write_u32(this + 0x258, result);
    write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x807C_ED84u32));
    write_u32(result.wrapping_add(4) as usize, 7);
    write_u32(result.wrapping_add(8) as usize, 0);
    call3(platform::rel(0x8076_0070usize), this as u32, 7, platform::rel(0x807C_ED30u32));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_ED88usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_01A0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8076_0340usize), this as u32);
    call1(platform::rel(0x8076_0250usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80760030` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80760030(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80760060` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80760060() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807602E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807602e0() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x807602F0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_807602f0(this: usize, arg4: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let result = call1(0x800F_60E0, this as u32);
        if result == 0 {
            write_u8(this + 0x139, 1);
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807604E0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807604e0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EDA4usize));
    let global_2 = read_f32(platform::rel(0x807C_EDA8usize));
    let global_3 = read_f32(platform::rel(0x807C_EDACusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_4DCCusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_4DD8usize), global);
    write_f32(platform::rel(0x8081_4DDCusize), global_2);
    write_f32(platform::rel(0x8081_4DE0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_0570u32), platform::rel(0x8083_2660u32), platform::rel(0x8081_4DC0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_266Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80760570` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80760570() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_4DC0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80760590` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80760590() -> u32 {
    let result = call1(0x8016_28C0, 0x254);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_05C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80760650` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_80760650(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1B4), 0x8016_5E70, 0x2C, 3);
        call2(0x8016_A340, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80760B80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80760b80() -> u32 {
    1
}

/// Reads the field at `+0x240`.
///
/// # Original (untabled)
/// - Address: `0x80761960` (`d_basesNP`), 20 bytes.
pub unsafe fn get_240_80761960(this: usize) -> u32 {
    let field_240 = read_u32(this + 0x240);
    field_240.wrapping_sub(3).leading_zeros() >> 5
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80761980` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80761980() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EDE0usize));
    let global_2 = read_f32(platform::rel(0x807C_EDE4usize));
    let global_3 = read_f32(platform::rel(0x807C_EDE8usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_501Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_5028usize), global);
    write_f32(platform::rel(0x8081_502Cusize), global_2);
    write_f32(platform::rel(0x8081_5030usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_1A10u32), platform::rel(0x8083_2670u32), platform::rel(0x8081_5010u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_267Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80761A10` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80761a10() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5010u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80761A30` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80761a30() -> u32 {
    let result = call1(0x8016_28C0, 0x2E0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_1A60usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80761C20` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802b9210_80761c20(this: usize) -> u32 {
    let result = call1(0x802B_9210, 0x1C);
    if result != 0 {
        write_u32(result as usize, 0x8032_14B0);
        write_u32(result.wrapping_add(4) as usize, 0);
        write_u32(result.wrapping_add(8) as usize, 0);
        write_u8(result.wrapping_add(0xC) as usize, 0);
        write_u8(result.wrapping_add(0xD) as usize, 0);
        write_u8(result.wrapping_add(0xE) as usize, 0);
        write_u32(result.wrapping_add(0x18) as usize, 0);
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x2DC, result);
    write_u32(result.wrapping_add(0x18) as usize, (field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x8081_5204u32)));
    let field_7f7eadfc = read_u16(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x8081_5204u32))) as usize) as i16 as u32;
    write_u32(result.wrapping_add(4) as usize, field_7f7eadfc.wrapping_sub(1));
    let field_7f7eadfa = read_u16(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x8081_5206u32))) as usize) as i16 as u32;
    write_u32(result.wrapping_add(8) as usize, field_7f7eadfa);
    call3(platform::rel(0x8076_1EB0usize), this as u32, field_7f7eadfc, (field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x8081_5204u32)));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EDF0usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_21B0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call2(platform::rel(0x8076_2010usize), this as u32, (this + 0x1AC) as u32);
    let global_2 = read_f32(platform::rel(0x807C_EDF4usize));
    write_f32(this + 0x2D8, global_2);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80761E30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80761e30(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80762250` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80169020_80762250(arg3: u32) -> u32 {
    let result = call1(0x8016_9020, arg3.wrapping_add(0x22C));
    let chosen: u32;
    if result != 0 {
        let method_call = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32);
        let result_2 = method_call(arg3.wrapping_add(0x22C));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        let result_3 = method_call(arg3.wrapping_add(0x22C), -result_2);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807622B0` (`d_basesNP`), 208 bytes.
pub unsafe fn call_80600160_807622b0() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_EE1Cusize));
    let global_3 = read_f32(platform::rel(0x807C_EE20usize));
    let global_4 = read_f32(platform::rel(0x807C_EE24usize));
    write_u32(platform::rel(0x8081_51ACusize), global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_4);
    write_f32(platform::rel(0x8081_51B8usize), global_2);
    write_f32(platform::rel(0x8081_51BCusize), global_3);
    write_f32(platform::rel(0x8081_51C0usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_2380u32), platform::rel(0x8083_2680u32), platform::rel(0x8081_51A0u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2690usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_268Cusize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_EDF4usize));
        let global_8 = read_f32(platform::rel(0x807C_EE28usize));
        write_f32(stack, global_7);
        write_f32(stack + 4, global_8);
        write_f32(stack + 8, global_7);
        write_f32(platform::rel(0x8081_5210usize), global_7);
        write_f32(platform::rel(0x8081_5214usize), global_8);
        write_f32(platform::rel(0x8081_5218usize), global_7);
        write_u8(platform::rel(0x8083_2690usize), 1);
        chosen = platform::rel(0x8081_51D0u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80762380` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80762380() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_51A0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807623A0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807623a0() -> u32 {
    let result = call1(0x8016_28C0, 0x1B0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_23D0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80762430` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8016a340_80762430(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x1A4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Stores 4 fields, starting at `+0x128`.
///
/// # Original (untabled)
/// - Address: `0x807624D0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_128_807624d0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EE30usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80762500` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_801015e0_80762500(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80762580` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80762580() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80762590` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80762590() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x139`.
///
/// # Original (untabled)
/// - Address: `0x807625A0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_139_807625a0(this: usize, arg4: u32) {
    if arg4 == 0xFFFF_FFFF {
        return;
    }
    write_u8(this + 0x139, 1);
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807625C0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807625c0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EE34usize));
    let global_2 = read_f32(platform::rel(0x807C_EE38usize));
    let global_3 = read_f32(platform::rel(0x807C_EE3Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_5384usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_5390usize), global);
    write_f32(platform::rel(0x8081_5394usize), global_2);
    write_f32(platform::rel(0x8081_5398usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_2650u32), platform::rel(0x8083_2698u32), platform::rel(0x8081_5378u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_26A4usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80762650` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80762650() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5378u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80762670` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80762670() -> u32 {
    let result = call1(0x8016_28C0, 0x26C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_26A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80762740` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_802dca98_80762740(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x224), 0x8016_76A0, 0x2C, 1);
        call4(0x802D_CA98, arg3.wrapping_add(0x1EC), platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_9D20, arg3.wrapping_add(0x1AC), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x18C), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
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
/// - Address: `0x80762810` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80762970_80762810(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x260, field_ac);
    write_f32(this + 0x264, field_b0);
    write_f32(this + 0x268, field_b4);
    let method_call = platform::guest_fn!(platform::rel(0x8076_2970usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0, field_ac);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4_2 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EE48usize));
    write_f32(this + 0x128, field_ac_2);
    write_f32(this + 0x12C, field_b0_2);
    write_f32(this + 0x130, field_b4_2);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_2BF0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4_2, field_b0_2, field_ac_2);
    call2(platform::rel(0x8076_2B30usize), this as u32, (this + 0x1AC) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80762930` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80762930(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80762960` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80762960() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80762C50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80762c50() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80762C60` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_80762fe0_80762c60(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        if arg5 != 0 {
            if arg4 == 2 {
                call1(platform::rel(0x8076_2FE0usize), this as u32);
            }
        }
        let chosen_2: u32;
        if arg4 == 2 {
            let result_2 = call1(platform::rel(0x8076_30C0usize), this as u32);
            chosen_2 = result_2;
        } else {
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0x68) as usize;
            let result_3 = call1(method, this as u32);
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807635A0` (`d_basesNP`), 324 bytes.
pub unsafe fn call_80600160_807635a0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_EE70usize));
    let global_3 = read_f32(platform::rel(0x807C_EE74usize));
    let global_4 = read_f32(platform::rel(0x807C_EE78usize));
    write_u32(platform::rel(0x8081_543Cusize), global);
    write_f32(stack + 0x48, global_2);
    write_f32(stack + 0x4C, global_3);
    write_f32(stack + 0x50, global_4);
    write_f32(platform::rel(0x8081_5448usize), global_2);
    write_f32(platform::rel(0x8081_544Cusize), global_3);
    write_f32(platform::rel(0x8081_5450usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_36F0u32), platform::rel(0x8083_26A8u32), platform::rel(0x8081_5430u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_26B8usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_26B4usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_EE5Cusize));
        write_f32(stack + 0x3C, global_7);
        write_f32(stack + 0x40, global_7);
        write_f32(stack + 0x44, global_7);
        write_f32(platform::rel(0x8081_5498usize), global_7);
        write_f32(platform::rel(0x8081_549Cusize), global_7);
        write_f32(platform::rel(0x8081_54A0usize), global_7);
        write_f32(stack + 0x30, global_7);
        write_f32(stack + 0x34, global_7);
        write_f32(stack + 0x38, global_7);
        write_f32(platform::rel(0x8081_54B0usize), global_7);
        write_f32(platform::rel(0x8081_54B4usize), global_7);
        write_f32(platform::rel(0x8081_54B8usize), global_7);
        write_f32(stack + 0x24, global_7);
        write_f32(stack + 0x28, global_7);
        write_f32(stack + 0x2C, global_7);
        write_f32(platform::rel(0x8081_54C8usize), global_7);
        write_f32(platform::rel(0x8081_54CCusize), global_7);
        write_f32(platform::rel(0x8081_54D0usize), global_7);
        write_f32(stack + 0x18, global_7);
        write_f32(stack + 0x1C, global_7);
        write_f32(stack + 0x20, global_7);
        write_f32(platform::rel(0x8081_54E0usize), global_7);
        write_f32(platform::rel(0x8081_54E4usize), global_7);
        write_f32(platform::rel(0x8081_54E8usize), global_7);
        write_f32(stack + 0xC, global_7);
        write_f32(stack + 0x10, global_7);
        write_f32(stack + 0x14, global_7);
        write_f32(platform::rel(0x8081_54F8usize), global_7);
        write_f32(platform::rel(0x8081_54FCusize), global_7);
        write_f32(platform::rel(0x8081_5500usize), global_7);
        write_f32(stack, global_7);
        write_f32(stack + 4, global_7);
        write_f32(stack + 8, global_7);
        write_f32(platform::rel(0x8081_5510usize), global_7);
        write_f32(platform::rel(0x8081_5514usize), global_7);
        write_f32(platform::rel(0x8081_5518usize), global_7);
        write_u8(platform::rel(0x8083_26B8usize), 1);
        chosen = platform::rel(0x8081_5494u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807636F0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807636f0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5430u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80763710` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80763710() -> u32 {
    let result = call1(0x8016_28C0, 0x3D8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_3740usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80763800` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_80763800(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x328), platform::rel(0x8064_B270u32), 0x38, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x304), 0x8016_A340, 0xC, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x1B4), platform::rel(0x8064_B270u32), 0x38, 6);
        call2(0x8016_A340, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x18C), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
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
/// - Address: `0x807638F0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_80763a30_807638f0(this: usize) -> u32 {
    call1(platform::rel(0x8076_3A30usize), this as u32);
    call1(platform::rel(0x8076_3C20usize), this as u32);
    call1(platform::rel(0x8076_3B70usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EE84usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80763960` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_801015e0_80763960(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method_2 = read_u32(object_1a8 + 0x1C) as usize;
    call1(method_2, (this + 0x1A8) as u32);
    call1(platform::rel(0x8076_3B70usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80763A20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80763a20() -> u32 {
    1
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80764300` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80764300() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5678u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80764320` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80764320() -> u32 {
    let result = call1(0x8016_28C0, 0x164);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_4350usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807643A0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_807643a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x154), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x138), 0xFFFF_FFFF);
        call2(0x800F_2770, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80764420` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80764420() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80764430` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80764430() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80764440` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80764440() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80764450` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80764450() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80764460` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80764460() -> u32 {
    0
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80764470` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80764470() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EEBCusize));
    let global_2 = read_f32(platform::rel(0x807C_EEC0usize));
    let global_3 = read_f32(platform::rel(0x807C_EEC4usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_589Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_58A8usize), global);
    write_f32(platform::rel(0x8081_58ACusize), global_2);
    write_f32(platform::rel(0x8081_58B0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_4500u32), platform::rel(0x8083_26D0u32), platform::rel(0x8081_5890u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_26DCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80764500` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80764500() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5890u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80764520` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80764520() -> u32 {
    let result = call1(0x8016_28C0, 0xF00);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_4550usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80764680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80764680() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807647F0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_807649b0_807647f0(this: usize) -> u32 {
    call1(platform::rel(0x8076_49B0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EEC8usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_4E00usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8076_4C80usize), this as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80764860` (`d_basesNP`), 176 bytes.
pub unsafe fn run_member_80764860(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_47c = read_u32(this + 0x47C);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_47c.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EECCu32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_EECCu32));
    call1(platform::rel(0x8076_5960usize), this as u32);
    call1(platform::rel(0x8076_4C00usize), this as u32);
    call1(platform::rel(0x8076_4C80usize), this as u32);
    let global = read_f32(platform::rel(0x8081_59B4usize));
    let global_2 = read_f32(platform::rel(0x8081_59B8usize));
    let method_call = platform::guest_fn!(platform::rel(0x8076_5A90usize), fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8081_5960u32), global, global_2);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807649A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807649a0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80765190` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_807995a0_80765190(arg3: u32) -> u32 {
    let pointer = read_u32(0x8042_A1A0) as usize;
    let result = call1(platform::rel(0x8079_95A0usize), pointer as u32);
    if result != 1 {
        let field_18c = u32::from(read_u8(pointer + 0x18C));
        if field_18c == 0 {
            return result;
        }
        let result_2 = call1(platform::rel(0x8079_95C0usize), pointer as u32);
        if result_2 != 1 {
            return result_2;
        }
    }
    let result_3 = call1(platform::rel(0x8076_4F00usize), arg3);
    result_3
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80765210` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8006cc00_80765210(this: usize) -> u32 {
    call1(0x8006_CC00, this as u32);
    let result_2 = call1(0x8006_CD40, this as u32);
    let field_454 = read_f32(this + 0x454);
    let field_46c = read_f32(this + 0x46C);
    if field_454 >= field_46c {
        let field_ac = read_f32(this + 0xAC);
        if field_ac > field_454 {
            let method_call = platform::guest_fn!(platform::rel(0x8076_5180usize), fn(u32, f32) -> u32);
            let result_3 = method_call(this as u32, field_454);
            return result_3;
        }
    }
    let field_454_2 = read_f32(this + 0x454);
    let field_46c_2 = read_f32(this + 0x46C);
    let chosen: u32;
    if field_454_2 < field_46c_2 {
        let field_ac_2 = read_f32(this + 0xAC);
        let chosen_2: u32;
        if field_ac_2 < field_454_2 {
            let method_call = platform::guest_fn!(platform::rel(0x8076_5180usize), fn(u32, f32) -> u32);
            let result_4 = method_call(this as u32, field_454_2);
            chosen_2 = result_4;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80765D40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80765d40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5930u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80765D60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80765d60() -> u32 {
    let result = call1(0x8016_28C0, 0x2D4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_5D90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80765E90` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80166a70_80765e90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x214), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x1E8), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x1BC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x184) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x184), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x144), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x128), 0xFFFF_FFFF);
        call2(0x8006_C7F0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80765F40` (`d_basesNP`), 376 bytes.
pub unsafe fn step_through_807665a0_80765f40(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x27C, field_4 & 0xF);
    call1(platform::rel(0x8076_65A0usize), this as u32);
    let field_27c = read_u32(this + 0x27C);
    if field_27c != 8 {
        write_u16(this + 0x2C4, (field_27c << 13) as u16);
    } else {
        write_u16(this + 0x2C4, 0);
    }
    let field_27c_2 = read_u32(this + 0x27C);
    let global = read_f32(platform::rel(0x807D_0984usize));
    let global_2 = read_f32(platform::rel(0x807D_0980usize));
    let global_3 = read_f32(platform::rel(0x807D_0988usize));
    let global_4 = read_f32(platform::rel(0x807D_098Cusize));
    let global_5 = read_u16(platform::rel(0x807D_09B8usize)) as i16 as u32;
    write_u8(this + 0x274, 1);
    write_u8(this + 0x275, 0);
    write_u8(this + 0x276, 0);
    write_u8(this + 0x277, 0);
    write_u8(this + 0x278, 0);
    write_f32(this + 0x288, global_2);
    write_f32(this + 0x28C, global);
    write_f32(this + 0x290, global_3);
    write_u16(this + 0x2C8, global_5 as u16);
    write_f32(this + 0x29C, global_4);
    if field_27c_2 == 8 {
        let global_6 = read_f32(platform::rel(0x807D_09A0usize));
        write_f32(this + 0x2A4, global_6);
    } else {
        let global_7 = read_f32(platform::rel(0x807C_EF50usize));
        write_f32(this + 0x2A4, global_7);
    }
    let field_2c4 = read_u16(this + 0x2C4) as i16 as u32;
    write_u16(this + 0x2C6, 0);
    let field_288 = read_f32(this + 0x288);
    let method_call = platform::guest_fn!(platform::rel(0x8076_69B0usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0xC) as u32, field_2c4, 1, platform::rel(0x807D_0000u32), 0, field_288, global, global_2);
    let local_1c = read_f32(stack + 0x14);
    let field_2c8 = read_u16(this + 0x2C8) as i16 as u32;
    let method_call = platform::guest_fn!(platform::rel(0x8076_6A70usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, stack as u32, field_2c8, local_1c);
    let local_10 = read_f32(stack + 8);
    let field_b4 = read_f32(this + 0xB4);
    let global_8 = read_f32(platform::rel(0x807C_EF50usize));
    let global_9 = read_f32(platform::rel(0x807C_EF54usize));
    let global_10 = read_u16(platform::rel(0x807D_09BAusize)) as i16 as u32;
    write_f32(this + 0x294, fadds(f64::from(field_b4), f64::from(local_10)));
    write_f32(this + 0x298, fadds(f64::from(field_b4), f64::from(local_10)));
    write_f32(this + 0x244, global_8);
    write_f32(this + 0x248, global_8);
    write_f32(this + 0x24C, global_8);
    write_u16(this + 0x100, global_10 as u16);
    write_f32(this + 0x2A0, global_9);
    write_u32(this + 0x280, 0);
    write_u32(this + 0x284, 0);
    write_f32(this + 0x2A8, global_8);
    write_f32(this + 0x2AC, global_8);
    write_f32(this + 0x2B0, global_8);
    write_u32(this + 0x270, 0);
    write_f32(this + 0x2C0, global_8);
    write_u32(this + 0x268, 0);
    write_u32(this + 0x26C, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807660C0` (`d_basesNP`), 284 bytes.
pub unsafe fn step_through_807668b0_807660c0(this: usize) -> u32 {
    let field_274 = u32::from(read_u8(this + 0x274));
    if field_274 != 0 {
        let field_275 = u32::from(read_u8(this + 0x275));
        if field_275 != 0 {
            call1(platform::rel(0x8076_68B0usize), this as u32);
            call1(platform::rel(0x8076_67C0usize), this as u32);
            call1(platform::rel(0x8076_6DF0usize), this as u32);
            let field_268 = read_u32(this + 0x268);
            if field_268 != 0 {
                let object_144 = read_u32(this + 0x144) as usize;
                let method_4 = read_u32(object_144 + 0x1C) as usize;
                call1(method_4, (this + 0x144) as u32);
                let field_27c = read_u32(this + 0x27C);
                if field_27c == 1 {
                    let object_1bc = read_u32(this + 0x1BC) as usize;
                    let method_6 = read_u32(object_1bc + 0x14) as usize;
                    call1(method_6, (this + 0x1BC) as u32);
                    return 1;
                }
                if field_27c == 5 {
                    let object_1bc_2 = read_u32(this + 0x1BC) as usize;
                    let method_2 = read_u32(object_1bc_2 + 0x14) as usize;
                    call1(method_2, (this + 0x1BC) as u32);
                    return 1;
                }
                if field_27c == 6 {
                    let object_1bc_3 = read_u32(this + 0x1BC) as usize;
                    let method = read_u32(object_1bc_3 + 0x14) as usize;
                    call1(method, (this + 0x1BC) as u32);
                    return 1;
                }
                if field_27c == 7 {
                    let object_1e8 = read_u32(this + 0x1E8) as usize;
                    let method_3 = read_u32(object_1e8 + 0x14) as usize;
                    call1(method_3, (this + 0x1E8) as u32);
                    return 1;
                }
                if field_27c == 8 {
                    let object_1bc_4 = read_u32(this + 0x1BC) as usize;
                    let method_5 = read_u32(object_1bc_4 + 0x14) as usize;
                    call1(method_5, (this + 0x1BC) as u32);
                    return 1;
                }
            }
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807661E0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80766f20_807661e0(this: usize) -> u32 {
    let field_274 = u32::from(read_u8(this + 0x274));
    let chosen: u32;
    if field_274 != 0 {
        let field_275 = u32::from(read_u8(this + 0x275));
        let chosen_2: u32;
        if field_275 != 0 {
            call1(platform::rel(0x8076_6F20usize), this as u32);
            let object_144 = read_u32(this + 0x144) as usize;
            let method = read_u32(object_144 + 0x14) as usize;
            let result_2 = call1(method, (this + 0x144) as u32);
            chosen_2 = result_2;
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
/// - Address: `0x80766240` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80766240() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80767440` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_80767840_80767440(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    if field_208 != 0 {
        let field_209 = u32::from(read_u8(this + 0x209));
        if field_209 != 0 {
            call1(platform::rel(0x8076_7840usize), this as u32);
            let object_144 = read_u32(this + 0x144) as usize;
            let method = read_u32(object_144 + 0x1C) as usize;
            call1(method, (this + 0x144) as u32);
            write_u8(this + 0x20A, 1);
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807674B0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_807678c0_807674b0(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    let chosen: u32;
    if field_208 != 0 {
        let field_20a = u32::from(read_u8(this + 0x20A));
        let chosen_2: u32;
        if field_20a != 0 {
            let field_20b = u32::from(read_u8(this + 0x20B));
            let chosen_3: u32;
            if field_20b == 0 {
                write_u8(this + 0x20A, 0);
                call1(platform::rel(0x8076_78C0usize), this as u32);
                let object_144 = read_u32(this + 0x144) as usize;
                let method = read_u32(object_144 + 0x14) as usize;
                let result_2 = call1(method, (this + 0x144) as u32);
                chosen_3 = result_2;
            } else {
                chosen_3 = this as u32;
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80767520` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_807678c0_80767520(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    let chosen: u32;
    if field_208 != 0 {
        let field_20a = u32::from(read_u8(this + 0x20A));
        let chosen_2: u32;
        if field_20a != 0 {
            let field_20b = u32::from(read_u8(this + 0x20B));
            let chosen_3: u32;
            if field_20b != 0 {
                write_u8(this + 0x20A, 0);
                call1(platform::rel(0x8076_78C0usize), this as u32);
                let object_144 = read_u32(this + 0x144) as usize;
                let method = read_u32(object_144 + 0x14) as usize;
                let result_2 = call1(method, (this + 0x144) as u32);
                chosen_3 = result_2;
            } else {
                chosen_3 = this as u32;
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
/// - Address: `0x80767590` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80767590() -> u32 {
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80767A30` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80767a30() -> u32 {
    let result = call1(0x8016_28C0, 0x23C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_7A60usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80767AE0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_80168d80_80767ae0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x1B4) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x1B4), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x18C), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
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
/// - Address: `0x80767B90` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_80767e20_80767b90(this: usize) -> u32 {
    call1(platform::rel(0x8076_7E20usize), this as u32);
    call1(platform::rel(0x8076_8010usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_EFD0usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_7D60usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8076_80A0usize), this as u32);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80767C00` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_801015e0_80767c00(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let global = read_f32(platform::rel(0x807C_EFC4usize));
    let global_2 = read_f32(platform::rel(0x807C_EFC8usize));
    let method_call = platform::guest_fn!(0x800F_C5C0, fn(u32, u32, f32, f32) -> u32);
    method_call(stack as u32, platform::rel(0x807C_EFB8u32), global, global_2);
    let local_8 = read_f32(stack);
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    let local_14 = read_f32(stack + 0xC);
    let local_18 = read_f32(stack + 0x10);
    let local_1c = read_f32(stack + 0x14);
    write_f32(platform::rel(0x8083_2740usize), local_8);
    write_f32(platform::rel(0x8083_2744usize), local_c);
    write_f32(platform::rel(0x8083_2748usize), local_10);
    write_f32(platform::rel(0x8083_274Cusize), local_14);
    write_f32(platform::rel(0x8083_2750usize), local_18);
    write_f32(platform::rel(0x8083_2754usize), local_1c);
    let method_call = platform::guest_fn!(platform::rel(0x8076_8590usize), fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, 0, platform::rel(0x8083_2740u32), local_18, local_14, local_10, local_c, local_8);
    if result_4 == 0 {
        write_u8(this + 0x210, 0);
    } else {
        let field_210 = u32::from(read_u8(this + 0x210));
        if field_210 == 0 {
            write_u8(this + 0x210, 1);
            let field_214 = read_u32(this + 0x214);
            call1(platform::rel(0x8076_9640usize), field_214);
        }
    }
    call1(platform::rel(0x8076_8470usize), this as u32);
    let global_3 = read_f32(platform::rel(0x807C_EFB8usize));
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x1C) as usize;
    call1(method, (this + 0x1A8) as u32);
    call1(platform::rel(0x8076_80A0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80767D30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80767d30(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80767E10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80767e10() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80768720` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80768720() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_EFE0usize));
    let global_2 = read_f32(platform::rel(0x807C_EFE4usize));
    let global_3 = read_f32(platform::rel(0x807C_EFE8usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_5E4Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_5E58usize), global);
    write_f32(platform::rel(0x8081_5E5Cusize), global_2);
    write_f32(platform::rel(0x8081_5E60usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_87B0u32), platform::rel(0x8083_2700u32), platform::rel(0x8081_5E40u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_270Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807687B0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807687b0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5E40u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807687D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807687d0() -> u32 {
    let result = call1(0x8016_28C0, 0x208);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_8800usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80768860` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8016a340_80768860(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_1fc = read_u32(this + 0x1FC) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_61C0u32));
        if (object_1fc as u32) != 0 {
            if (object_1fc as u32) != 0 {
                let vtable = read_u32(object_1fc) as usize;
                let method_2 = read_u32(vtable + 8) as usize;
                call2(method_2, object_1fc as u32, 1);
            }
        }
        let object_200 = read_u32(this + 0x200) as usize;
        if (object_200 as u32) != 0 {
            if (object_200 as u32) != 0 {
                let vtable_2 = read_u32(object_200) as usize;
                let method = read_u32(vtable_2 + 8) as usize;
                call2(method, object_200 as u32, 1);
            }
        }
        call2(0x8016_A340, (this + 0x1A4) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x188) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8016_A340, (this + 0x158) as u32, 0xFFFF_FFFF);
            call2(0x8016_A780, (this + 0x13C) as u32, 0xFFFF_FFFF);
            call2(0x800F_2770, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80768950` (`d_basesNP`), 296 bytes.
pub unsafe fn step_through_802b9210_80768950(this: usize) -> u32 {
    let result = call1(0x802B_9210, 0x1C);
    if result != 0 {
        write_u32(result as usize, 0x8032_14B0);
        write_u32(result.wrapping_add(4) as usize, 0);
        write_u32(result.wrapping_add(8) as usize, 0);
        write_u8(result.wrapping_add(0xC) as usize, 0);
        write_u8(result.wrapping_add(0xD) as usize, 0);
        write_u8(result.wrapping_add(0xE) as usize, 0);
        write_u32(result.wrapping_add(0x18) as usize, 0);
    }
    write_u32(this + 0x200, result);
    write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x8081_6078u32));
    let global = read_u16(platform::rel(0x8081_6078usize)) as i16 as u32;
    write_u32(result.wrapping_add(4) as usize, global.wrapping_sub(1));
    let global_2 = read_u16(platform::rel(0x8081_607Ausize)) as i16 as u32;
    write_u32(result.wrapping_add(8) as usize, global_2);
    write_u32(this + 0x1E4, 0xFFFF_FFFF);
    call3(platform::rel(0x8076_8D70usize), this as u32, global_2, platform::rel(0x8081_6028u32));
    call1(platform::rel(0x8076_8A80usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x807C_EFF0usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_3);
    let method_call = platform::guest_fn!(0x802B_9210, fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call(0x40, field_b4, field_b0, field_ac);
    if result_4 != 0 {
        write_u32(result_4 as usize, platform::rel(0x8081_4A34u32));
        let global_4 = read_f32(platform::rel(0x807C_EFF4usize));
        write_f32(result_4.wrapping_add(0xC) as usize, global_4);
        write_u32(result_4.wrapping_add(0x20) as usize, 0);
        write_u8(result_4.wrapping_add(0x28) as usize, 0);
    }
    write_u32(this + 0x1FC, result_4);
    write_u32(result_4.wrapping_add(0x3C) as usize, platform::rel(0x8081_6050u32));
    call2(platform::rel(0x8076_8E40usize), this as u32, platform::rel(0x8081_6028u32));
    write_u8(this + 0x205, 0);
    write_u8(this + 0x1BC, 1);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80768BA0` (`d_basesNP`), 336 bytes.
pub unsafe fn run_member_80768ba0(this: usize) -> u32 {
    let object_200 = read_u32(this + 0x200) as usize;
    let vtable = read_u32(object_200) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    call1(method, object_200 as u32);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result_2 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_2 != 0 {
        let result_3 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method_2 = read_u32(object_60 + 0x60) as usize;
        call3(method_2, this as u32, result_3, field_164);
    }
    let field_1b0 = read_u32(this + 0x1B0);
    if field_1b0 != 3 {
        let result_5 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
        if result_5 != 0 {
            let result_6 = call1(0x8010_15E0, pointer as u32);
            if result_6 == 0x38 {
                let result_7 = call1(0x8010_15E0, pointer as u32);
                if result_7 != 0x4D {
                    let result_8 = call1(0x8010_15E0, pointer as u32);
                    if result_8 != 0x4C {
                        let field_1b0_2 = read_u32(this + 0x1B0);
                        let (member, receiver) =
                            ptmf_scall_target(this, Descriptor::new(field_1b0_2.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EFF8u32)) as usize));
                        call2(member, receiver as u32, platform::rel(0x807C_EFF8u32));
                    }
                }
                let field_1d4 = u32::from(read_u8(this + 0x1D4));
                if field_1d4 != 0 {
                    let result_10 = call1(0x8010_15E0, pointer as u32);
                    if result_10 != 0x56 {
                        let field_1fc = read_u32(this + 0x1FC);
                        call1(0x8010_37C0, field_1fc);
                    }
                }
                let global = read_f32(platform::rel(0x8081_6038usize));
                let global_2 = read_f32(platform::rel(0x8081_603Cusize));
                let method_call = platform::guest_fn!(0x800F_6910, fn(u32, u32, f32, f32) -> u32);
                method_call(this as u32, platform::rel(0x8081_6028u32), global, global_2);
                call1(platform::rel(0x8076_8E40usize), this as u32);
                return 1;
            }
        }
        let field_205 = u32::from(read_u8(this + 0x205));
        if field_205 == 0 {
            let result_14 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
            if result_14 != 0 {
                let field_1d4_2 = u32::from(read_u8(this + 0x1D4));
                if field_1d4_2 != 0 {
                    let result_15 = call1(0x8010_15E0, pointer as u32);
                    if result_15 != 0x56 {
                        let field_1fc_2 = read_u32(this + 0x1FC);
                        call1(0x8010_37C0, field_1fc_2);
                    }
                }
                let global_3 = read_f32(platform::rel(0x8081_6038usize));
                let global_4 = read_f32(platform::rel(0x8081_603Cusize));
                let method_call = platform::guest_fn!(0x800F_6910, fn(u32, u32, f32, f32) -> u32);
                method_call(this as u32, platform::rel(0x8081_6028u32), global_3, global_4);
                call1(platform::rel(0x8076_8E40usize), this as u32);
                return 1;
            }
        }
    }
    let result_19 = call1(0x8010_15E0, pointer as u32);
    if result_19 != 0x4D {
        let result_20 = call1(0x8010_15E0, pointer as u32);
        if result_20 != 0x4C {
            let field_1b0_3 = read_u32(this + 0x1B0);
            let (member_2, receiver_2) =
                ptmf_scall_target(this, Descriptor::new(field_1b0_3.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_EFF8u32)) as usize));
            call2(member_2, receiver_2 as u32, platform::rel(0x807C_EFF8u32));
        }
    }
    let field_1d4_3 = u32::from(read_u8(this + 0x1D4));
    if field_1d4_3 != 0 {
        let result_22 = call1(0x8010_15E0, pointer as u32);
        if result_22 != 0x56 {
            let field_1fc_3 = read_u32(this + 0x1FC);
            call1(0x8010_37C0, field_1fc_3);
        }
    }
    let global_5 = read_f32(platform::rel(0x8081_6038usize));
    let global_6 = read_f32(platform::rel(0x8081_603Cusize));
    let method_call = platform::guest_fn!(0x800F_6910, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8081_6028u32), global_5, global_6);
    call1(platform::rel(0x8076_8E40usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80768D60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80768d60() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80769000` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80769ff0_80769000(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8076_9FF0usize), arg3);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_9040usize), arg3);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807690E0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_807695f0_807690e0(this: usize) -> u32 {
    let result = call1(platform::rel(0x8076_95F0usize), this as u32);
    let chosen: u32;
    if result == 0 {
        write_u8(this + 0x204, 0);
        let result_2 = call1(platform::rel(0x8076_8F50usize), this as u32);
        chosen = result_2;
    } else {
        let result_3 = call1(platform::rel(0x8076_9620usize), this as u32);
        if result_3 != 0 {
            write_u8(this + 0x1F8, 1);
        }
        let field_1f8 = u32::from(read_u8(this + 0x1F8));
        let chosen_2: u32;
        if field_1f8 != 0 {
            let field_1b8 = read_u32(this + 0x1B8);
            let chosen_3: u32;
            if (field_1b8 as i32) > 0 {
                write_u32(this + 0x1B8, field_1b8.wrapping_sub(1));
                chosen_3 = field_1b8;
            } else {
                let result_4 = call1(platform::rel(0x8076_9290usize), this as u32);
                chosen_3 = result_4;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076A090` (`d_basesNP`), 388 bytes.
pub unsafe fn call_80600160_8076a090() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F040usize));
    let global_2 = read_f32(platform::rel(0x807C_F044usize));
    let global_3 = read_f32(platform::rel(0x807C_F048usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_6004usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_6010usize), global);
    write_f32(platform::rel(0x8081_6014usize), global_2);
    write_f32(platform::rel(0x8081_6018usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_A220u32), platform::rel(0x8083_2710u32), platform::rel(0x8081_5FF8u32), global_2, global);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2758usize)));
    let global_6 = read_f32(0x8037_7DD4);
    let global_7 = read_f32(0x8037_7DC8);
    let global_8 = read_f32(0x8037_7DD0);
    let global_9 = read_f32(0x8037_7DCC);
    let global_10 = read_u32(0x8042_CF84);
    let global_11 = read_f32(0x8037_7DDC);
    let global_12 = read_f32(0x8037_7DD8);
    write_u32(platform::rel(0x8083_271Cusize), global_10);
    write_f32(platform::rel(0x8083_2720usize), global_6);
    write_f32(platform::rel(0x8083_2724usize), global_12);
    write_f32(platform::rel(0x8083_2728usize), global_11);
    write_f32(platform::rel(0x8083_272Cusize), global_7);
    write_f32(platform::rel(0x8083_2730usize), global_9);
    write_f32(platform::rel(0x8083_2734usize), global_8);
    write_f32(platform::rel(0x8083_2740usize), global_7);
    write_f32(platform::rel(0x8083_2744usize), global_9);
    write_f32(platform::rel(0x8083_2748usize), global_8);
    write_f32(platform::rel(0x8083_274Cusize), global_7);
    write_f32(platform::rel(0x8083_2750usize), global_9);
    write_f32(platform::rel(0x8083_2754usize), global_8);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        write_u8(platform::rel(0x8083_2758usize), 1);
        write_f32(platform::rel(0x8081_607Cusize), global_7);
        write_f32(platform::rel(0x8081_6080usize), global_9);
        write_f32(platform::rel(0x8081_6084usize), global_8);
        write_f32(platform::rel(0x8081_6094usize), global_7);
        write_f32(platform::rel(0x8081_6098usize), global_9);
        write_f32(platform::rel(0x8081_609Cusize), global_8);
        write_f32(platform::rel(0x8081_60ACusize), global_7);
        write_f32(platform::rel(0x8081_60B0usize), global_9);
        write_f32(platform::rel(0x8081_60B4usize), global_8);
        write_f32(platform::rel(0x8081_60C4usize), global_7);
        write_f32(platform::rel(0x8081_60C8usize), global_9);
        write_f32(platform::rel(0x8081_60CCusize), global_8);
        write_f32(platform::rel(0x8081_60DCusize), global_7);
        write_f32(platform::rel(0x8081_60E0usize), global_9);
        write_f32(platform::rel(0x8081_60E4usize), global_8);
        write_f32(platform::rel(0x8081_60F4usize), global_7);
        write_f32(platform::rel(0x8081_60F8usize), global_9);
        write_f32(platform::rel(0x8081_60FCusize), global_8);
        write_f32(platform::rel(0x8081_610Cusize), global_7);
        write_f32(platform::rel(0x8081_6110usize), global_9);
        write_f32(platform::rel(0x8081_6114usize), global_8);
        write_f32(platform::rel(0x8081_6124usize), global_7);
        write_f32(platform::rel(0x8081_6128usize), global_9);
        write_f32(platform::rel(0x8081_612Cusize), global_8);
        write_f32(platform::rel(0x8081_613Cusize), global_7);
        write_f32(platform::rel(0x8081_6140usize), global_9);
        write_f32(platform::rel(0x8081_6144usize), global_8);
        write_f32(platform::rel(0x8081_6154usize), global_7);
        write_f32(platform::rel(0x8081_6158usize), global_9);
        write_f32(platform::rel(0x8081_615Cusize), global_8);
        chosen = platform::rel(0x8081_6028u32);
    } else {
        chosen = platform::rel(0x8083_2740u32);
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076A220` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076a220() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_5FF8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076A240` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076a240() -> u32 {
    let result = call1(0x8016_28C0, 0x208);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_A270usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076A2F0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_8076a2f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1B4), platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_A340, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
                call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
                call2(0x800F_2770, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8076A430` (`d_basesNP`), 256 bytes.
pub unsafe fn run_member_8076a430(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method_2 = read_u32(object_60 + 0x60) as usize;
        call3(method_2, this as u32, result_2, field_164);
    }
    let result_4 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_4 != 0 {
        let result_5 = call1(0x8010_15E0, pointer as u32);
        if result_5 != 0x70 {
            let field_184 = read_u32(this + 0x184);
            if (field_184 as i32) >= 0 {
                let global = read_u32(0x8042_A18C);
                call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
            } else {
                let global_2 = read_f32(platform::rel(0x807C_F078usize));
                write_f32(this + 0xB0, global_2);
            }
            let object_1a8 = read_u32(this + 0x1A8) as usize;
            let method = read_u32(object_1a8 + 0x1C) as usize;
            call1(method, (this + 0x1A8) as u32);
            call1(platform::rel(0x8076_A6A0usize), this as u32);
            return 1;
        }
    }
    let field_1f0 = read_u32(this + 0x1F0);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_1f0.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F054u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_F054u32));
    call1(platform::rel(0x8076_B090usize), this as u32);
    let field_184_2 = read_u32(this + 0x184);
    if (field_184_2 as i32) >= 0 {
        let global_3 = read_u32(0x8042_A18C);
        call3(0x8010_06C0, global_3, field_184_2, (this + 0xAC) as u32);
    } else {
        let global_4 = read_f32(platform::rel(0x807C_F078usize));
        write_f32(this + 0xB0, global_4);
    }
    let object_1a8_2 = read_u32(this + 0x1A8) as usize;
    let method_3 = read_u32(object_1a8_2 + 0x1C) as usize;
    call1(method_3, (this + 0x1A8) as u32);
    call1(platform::rel(0x8076_A6A0usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076A8A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076a8a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076A990` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8076afe0_8076a990(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_dc = read_f32(this + 0xDC);
    let field_1f8 = read_f32(this + 0x1F8);
    let chosen: u32;
    if field_dc >= field_1f8 {
        let method_call = platform::guest_fn!(platform::rel(0x8076_AFE0usize), fn(u32, f32, f32, f32) -> u32);
        method_call(this as u32, value1, value2, field_dc);
        let global = read_u32(0x8042_A27C);
        call4(0x8010_5240, global, 0x71, (this + 0xAC) as u32, 1);
        let global_2 = read_u32(0x8042_A27C);
        call4(0x8010_5240, global_2, 0x6F, (this + 0xAC) as u32, 1);
        let result_4 = call1(platform::rel(0x8076_A890usize), this as u32);
        chosen = result_4;
    } else {
        let field_1f4 = read_f32(this + 0x1F4);
        let field_e4 = read_f32(this + 0xE4);
        let field_e0 = read_f32(this + 0xE0);
        write_f32(stack, fadds(f64::from(field_dc), f64::from(field_1f4)));
        write_f32(stack + 4, fadds(f64::from(field_e0), f64::from(field_1f4)));
        write_f32(stack + 8, fadds(f64::from(field_e4), f64::from(field_1f4)));
        write_f32(this + 0xDC, fadds(f64::from(field_dc), f64::from(field_1f4)));
        write_f32(this + 0xE0, fadds(f64::from(field_e0), f64::from(field_1f4)));
        write_f32(this + 0xE4, fadds(f64::from(field_e4), f64::from(field_1f4)));
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x8076A890`.
///
/// # Original (untabled)
/// - Address: `0x8076AAB0` (`d_basesNP`), 116 bytes.
pub unsafe fn call_8076a890_8076aab0(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F088usize));
    let field_dc = read_f32(this + 0xDC);
    let chosen: u32;
    if field_dc <= global {
        write_u8(this + 0x124, 0);
        let method_call = platform::guest_fn!(platform::rel(0x8076_A890usize), fn(u32, f32, f32, f32) -> u32);
        let result = method_call(this as u32, value1, value2, field_dc);
        chosen = result;
    } else {
        let field_1f4 = read_f32(this + 0x1F4);
        let field_e4 = read_f32(this + 0xE4);
        let field_e0 = read_f32(this + 0xE0);
        write_f32(stack, fadds(f64::from(field_dc), f64::from(field_1f4)));
        write_f32(stack + 4, fadds(f64::from(field_e0), f64::from(field_1f4)));
        write_f32(stack + 8, fadds(f64::from(field_e4), f64::from(field_1f4)));
        write_f32(this + 0xDC, fadds(f64::from(field_dc), f64::from(field_1f4)));
        write_f32(this + 0xE0, fadds(f64::from(field_e0), f64::from(field_1f4)));
        write_f32(this + 0xE4, fadds(f64::from(field_e4), f64::from(field_1f4)));
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076B130` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076b130() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F0A8usize));
    let global_2 = read_f32(platform::rel(0x807C_F0ACusize));
    let global_3 = read_f32(platform::rel(0x807C_F0B0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_624Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_6258usize), global);
    write_f32(platform::rel(0x8081_625Cusize), global_2);
    write_f32(platform::rel(0x8081_6260usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_B1C0u32), platform::rel(0x8083_2760u32), platform::rel(0x8081_6240u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_276Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076B1C0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076b1c0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_6240u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076B1E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076b1e0() -> u32 {
    let result = call1(0x8016_28C0, 0x294);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_B210usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076B260` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8076b4a0_8076b260(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x8076_B4A0usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076B2C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076b2c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076B2D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076b2d0() {
}

/// Stores 2 fields, starting at `+0x288`.
///
/// # Original (untabled)
/// - Address: `0x8076B2E0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_288_8076b2e0(this: usize) {
    write_u32(this + 0x288, platform::rel(0x8081_6408u32));
    let global = read_u32(platform::rel(0x8081_6410usize));
    write_u32(this + 0x28C, global);
}

/// Returns the address `0x808164A0`.
///
/// # Original (untabled)
/// - Address: `0x8076B300` (`d_basesNP`), 12 bytes.
pub unsafe fn address_of_808164a0_8076b300() -> u32 {
    platform::rel(0x8081_64A0u32)
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076B310` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076b310() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F0B8usize));
    let global_2 = read_f32(platform::rel(0x807C_F0BCusize));
    let global_3 = read_f32(platform::rel(0x807C_F0C0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_63D4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_63E0usize), global);
    write_f32(platform::rel(0x8081_63E4usize), global_2);
    write_f32(platform::rel(0x8081_63E8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_B3A0u32), platform::rel(0x8083_2770u32), platform::rel(0x8081_63C8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_277Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076B3A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076b3a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_63C8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076B3C0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076b3c0() -> u32 {
    let result = call1(0x8016_28C0, 0x290);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_B3F0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076B5D0` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_801015e0_8076b5d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60 + 0x7C) as usize;
    call1(method_4, this as u32);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result_2 = call1(0x8010_15E0, pointer as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_5 = read_u32(object_60_2 + 0x60) as usize;
    call3(method_5, this as u32, result_2, field_164);
    let field_4 = read_u32(this + 4);
    let global = read_u32(platform::rel(0x8083_278Cusize));
    if global != field_4 & 0xFF {
        let field_184 = read_u32(this + 0x184);
        if (field_184 as i32) >= 0 {
            let global_2 = read_u32(0x8042_A18C);
            call3(0x8010_06C0, global_2, field_184, (this + 0xAC) as u32);
        }
    }
    let object_1e8 = read_u32(this + 0x1E8) as usize;
    let method = read_u32(object_1e8 + 0x14) as usize;
    call1(method, (this + 0x1E8) as u32);
    let object_220 = read_u32(this + 0x220) as usize;
    let method_3 = read_u32(object_220 + 0x14) as usize;
    call1(method_3, (this + 0x220) as u32);
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method_2 = read_u32(object_1a8 + 0x1C) as usize;
    call1(method_2, (this + 0x1A8) as u32);
    call1(platform::rel(0x8076_B9B0usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076B6C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076b6c0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8076B6D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8076b6d0(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8076B700` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8076b700() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076B9A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076b9a0() {
}

/// Returns the address `0x80816668`.
///
/// # Original (untabled)
/// - Address: `0x8076BDC0` (`d_basesNP`), 12 bytes.
pub unsafe fn address_of_80816668_8076bdc0() -> u32 {
    platform::rel(0x8081_6668u32)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076BDD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076bdd0() {
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076BDE0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076bde0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F0E4usize));
    let global_2 = read_f32(platform::rel(0x807C_F0E8usize));
    let global_3 = read_f32(platform::rel(0x807C_F0ECusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_64CCusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_64D8usize), global);
    write_f32(platform::rel(0x8081_64DCusize), global_2);
    write_f32(platform::rel(0x8081_64E0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_BE70u32), platform::rel(0x8083_2780u32), platform::rel(0x8081_64C0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_278Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076BE70` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076be70() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_64C0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076BE90` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076be90() -> u32 {
    let result = call1(0x8016_28C0, 0x290);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_BEC0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076BF00` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8076b4a0_8076bf00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x8076_B4A0usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076BF60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076bf60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076BF70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076bf70() {
}

/// Stores 2 fields, starting at `+0x288`.
///
/// # Original (untabled)
/// - Address: `0x8076BF80` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_288_8076bf80(this: usize) {
    write_u32(this + 0x288, platform::rel(0x8081_66D0u32));
    let global = read_u32(platform::rel(0x8081_66D8usize));
    write_u32(this + 0x28C, global);
}

/// Returns the address `0x80816768`.
///
/// # Original (untabled)
/// - Address: `0x8076BFA0` (`d_basesNP`), 12 bytes.
pub unsafe fn address_of_80816768_8076bfa0() -> u32 {
    platform::rel(0x8081_6768u32)
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076BFB0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076bfb0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F0F0usize));
    let global_2 = read_f32(platform::rel(0x807C_F0F4usize));
    let global_3 = read_f32(platform::rel(0x807C_F0F8usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_669Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_66A8usize), global);
    write_f32(platform::rel(0x8081_66ACusize), global_2);
    write_f32(platform::rel(0x8081_66B0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_C040u32), platform::rel(0x8083_2790u32), platform::rel(0x8081_6690u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_279Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076C040` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076c040() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_6690u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076C060` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076c060() -> u32 {
    let result = call1(0x8016_28C0, 0x294);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_C090usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076C0E0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8076b4a0_8076c0e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x8076_B4A0usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076C140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076c140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076C150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076c150() {
}

/// Stores 2 fields, starting at `+0x288`.
///
/// # Original (untabled)
/// - Address: `0x8076C160` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_288_8076c160(this: usize) {
    write_u32(this + 0x288, platform::rel(0x8081_67D8u32));
    let global = read_u32(platform::rel(0x8081_67E0usize));
    write_u32(this + 0x28C, global);
}

/// Returns the address `0x80816870`.
///
/// # Original (untabled)
/// - Address: `0x8076C180` (`d_basesNP`), 12 bytes.
pub unsafe fn address_of_80816870_8076c180() -> u32 {
    platform::rel(0x8081_6870u32)
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076C190` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076c190() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F100usize));
    let global_2 = read_f32(platform::rel(0x807C_F104usize));
    let global_3 = read_f32(platform::rel(0x807C_F108usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_67A4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_67B0usize), global);
    write_f32(platform::rel(0x8081_67B4usize), global_2);
    write_f32(platform::rel(0x8081_67B8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_C220u32), platform::rel(0x8083_27A0u32), platform::rel(0x8081_6798u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_27ACusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076C220` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076c220() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_6798u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076C240` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076c240() -> u32 {
    let result = call1(0x8016_28C0, 0x1BC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_C270usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076C2B0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8016a340_8076c2b0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_188 = read_u32(this + 0x188) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_6968u32));
        if (object_188 as u32) != 0 {
            if (object_188 as u32) != 0 {
                let vtable = read_u32(object_188) as usize;
                let method = read_u32(vtable + 8) as usize;
                call2(method, object_188 as u32, 1);
            }
        }
        if (this as u32) != 0 {
            call2(0x8016_A340, (this + 0x158) as u32, 0xFFFF_FFFF);
            call2(0x8016_A780, (this + 0x13C) as u32, 0xFFFF_FFFF);
            call2(0x800F_2770, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8076C3E0` (`d_basesNP`), 164 bytes.
pub unsafe fn run_member_8076c3e0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_2, field_164);
    } else {
        let field_190 = read_u32(this + 0x190);
        let (member, receiver) =
            ptmf_scall_target(this, Descriptor::new(field_190.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F134u32)) as usize));
        call2(member, receiver as u32, platform::rel(0x807C_F134u32));
    }
    call1(platform::rel(0x8076_D140usize), this as u32);
    call1(platform::rel(0x8076_C580usize), this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076C490` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_800d7020_8076c490(this: usize) -> u32 {
    let field_188 = read_u32(this + 0x188);
    call1(0x800D_7020, field_188);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8076C4D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8076c4d0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076C6C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076c6c0() {
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076D2D0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076d2d0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F188usize));
    let global_2 = read_f32(platform::rel(0x807C_F18Cusize));
    let global_3 = read_f32(platform::rel(0x807C_F190usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_689Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_68A8usize), global);
    write_f32(platform::rel(0x8081_68ACusize), global_2);
    write_f32(platform::rel(0x8081_68B0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_D360u32), platform::rel(0x8083_27B0u32), platform::rel(0x8081_6890u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_27BCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076D360` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076d360() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_6890u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076D380` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076d380() -> u32 {
    let result = call1(0x8016_28C0, 0x360);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_D3B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076D430` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_8076d430(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1E8), platform::rel(0x8064_B270u32), 0x38, 6);
        call2(0x8016_9D20, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8016_A340, arg3.wrapping_add(0x158), 0xFFFF_FFFF);
            call2(0x8016_A780, arg3.wrapping_add(0x13C), 0xFFFF_FFFF);
            call2(0x800F_2770, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076D4E0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8076d680_8076d4e0(this: usize) -> u32 {
    call1(platform::rel(0x8076_D680usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F20Cusize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8076_D7F0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8076_D8A0usize), this as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x8076D550` (`d_basesNP`), 208 bytes.
pub unsafe fn run_member_8076d550(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method = read_u32(object_60 + 0x60) as usize;
        call3(method, this as u32, result_2, field_164);
    }
    let field_33c = read_u32(this + 0x33C);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_33c.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F210u32)) as usize));
    call2(member, receiver as u32, field_33c.wrapping_mul(0xC));
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method_2 = read_u32(object_1a8 + 0x1C) as usize;
    call1(method_2, (this + 0x1A8) as u32);
    let global = read_f32(platform::rel(0x807C_F22Cusize));
    let global_2 = read_f32(platform::rel(0x807C_F228usize));
    let method_call = platform::guest_fn!(0x800F_6810, fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_2, global, global, global);
    call1(platform::rel(0x8076_D7F0usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8076D670` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8076d670() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8076D8D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8076d8d0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076D920` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8076da30_8076d920(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8076_DA30usize), arg3);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_D8B0usize), arg3);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}
