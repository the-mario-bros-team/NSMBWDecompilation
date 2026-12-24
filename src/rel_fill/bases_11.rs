//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076D960` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8076d8e0_8076d960(this: usize, arg4: u32, arg5: u32) -> u32 {
    if arg4 != 0xFFFF_FFFF {
        if arg5 != 0 {
            if arg4 == 0x43 {
                let result = call2(platform::rel(0x8076_D8E0usize), this as u32, 0);
                if arg4.wrapping_sub(0x43) > 3 {
                    write_u8(this + 0x139, 1);
                }
                return result;
            }
            if arg4 == 0x45 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0x68) as usize;
                let result_2 = call1(method, this as u32);
                if arg4.wrapping_sub(0x43) > 3 {
                    write_u8(this + 0x139, 1);
                }
                return result_2;
            }
            if arg4 == 0x46 {
                let result_3 = call2(platform::rel(0x8076_D8E0usize), this as u32, 2);
                if arg4.wrapping_sub(0x43) > 3 {
                    write_u8(this + 0x139, 1);
                }
                return result_3;
            }
            if arg4 == 0x44 {
                let result_4 = call2(platform::rel(0x8076_D8E0usize), this as u32, 3);
                if arg4.wrapping_sub(0x43) > 3 {
                    write_u8(this + 0x139, 1);
                }
                return result_4;
            }
        }
        if arg4.wrapping_sub(0x43) > 3 {
            write_u8(this + 0x139, 1);
        }
    }
    this as u32
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8076E580` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8076e580() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F280usize));
    let global_2 = read_f32(platform::rel(0x807C_F284usize));
    let global_3 = read_f32(platform::rel(0x807C_F288usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_69F4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_6A00usize), global);
    write_f32(platform::rel(0x8081_6A04usize), global_2);
    write_f32(platform::rel(0x8081_6A08usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8076_E610u32), platform::rel(0x8083_27C0u32), platform::rel(0x8081_69E8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_27CCusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8076E610` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8076e610() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_69E8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8076E630` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8076e630() -> u32 {
    let result = call1(0x8016_28C0, 0x4C4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8076_E6C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8076EC50` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8076e660_8076ec50(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if field_4 & 0xF == 0 {
        let result = call1(platform::rel(0x8076_E660usize), 1);
        if result != 0 {
            write_u8(result.wrapping_add(0x124) as usize, 1);
        }
    }
    let global = read_u32(platform::rel(0x8083_27E0usize));
    if global != 0 {
        call2(0x8010_6200, global, 1);
        write_u32(platform::rel(0x8083_27E0usize), 0);
    }
    let pointer = read_u32(platform::rel(0x8083_27E4usize)) as usize;
    if (pointer as u32) != 0 {
        if (pointer as u32) != 0 {
            let vtable = read_u32(pointer) as usize;
            let method = read_u32(vtable + 8) as usize;
            call2(method, pointer as u32, 1);
        }
        write_u32(platform::rel(0x8083_27E4usize), 0);
    }
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80770E70` (`d_basesNP`), 268 bytes.
pub unsafe fn call_80600160_80770e70() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_F350usize));
    let global_3 = read_f32(platform::rel(0x807C_F354usize));
    let global_4 = read_f32(platform::rel(0x807C_F358usize));
    write_u32(platform::rel(0x8081_6BC0usize), global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_4);
    write_f32(platform::rel(0x8081_6BCCusize), global_2);
    write_f32(platform::rel(0x8081_6BD0usize), global_3);
    write_f32(platform::rel(0x8081_6BD4usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_0F80u32), platform::rel(0x8083_27D0u32), platform::rel(0x8081_6BB4u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_28F8usize)));
    let global_6 = read_f32(0x8037_7DC8);
    let global_7 = read_u32(0x8042_CF84);
    let global_8 = read_f32(0x8037_7DD0);
    let global_9 = read_f32(0x8037_7DCC);
    write_u32(platform::rel(0x8083_27DCusize), global_7);
    write_f32(platform::rel(0x8083_27F0usize), global_6);
    write_f32(platform::rel(0x8083_27F4usize), global_9);
    write_f32(platform::rel(0x8083_27F8usize), global_8);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_10 = read_f32(platform::rel(0x807C_F2A4usize));
        let global_11 = read_f32(platform::rel(0x807C_F35Cusize));
        write_f32(platform::rel(0x8081_6C10usize), global_6);
        write_f32(platform::rel(0x8081_6C14usize), global_9);
        write_f32(platform::rel(0x8081_6C18usize), global_8);
        write_f32(platform::rel(0x8081_6C1Cusize), global_6);
        write_f32(platform::rel(0x8081_6C20usize), global_9);
        write_f32(platform::rel(0x8081_6C24usize), global_8);
        write_f32(stack, global_10);
        write_f32(stack + 4, global_11);
        write_f32(stack + 8, global_10);
        write_f32(platform::rel(0x8081_6C8Cusize), global_10);
        write_f32(platform::rel(0x8081_6C90usize), global_11);
        write_f32(platform::rel(0x8081_6C94usize), global_10);
        write_u8(platform::rel(0x8083_28F8usize), 1);
        chosen = platform::rel(0x8081_6BE8u32);
    } else {
        chosen = platform::rel(0x8083_27F0u32);
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80770F80` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80770f80() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_6BB4u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80770FA0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80770fa0() -> u32 {
    let result = call1(0x8016_28C0, 0x228);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_0FD0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80771050` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_80771050(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1E8), platform::rel(0x8064_B270u32), 0x38, 1);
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
/// - Address: `0x80771100` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80771240_80771100(this: usize) -> u32 {
    call1(platform::rel(0x8077_1240usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F374usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8077_13B0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call2(platform::rel(0x8077_12F0usize), this as u32, (this + 0x1A8) as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80771170` (`d_basesNP`), 140 bytes.
pub unsafe fn run_member_80771170(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_224 = read_u32(this + 0x224);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_224.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F378u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_F378u32));
    call2(platform::rel(0x8077_12F0usize), this as u32, (this + 0x1A8) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80771200` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80771200(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80771230` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80771230() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807713E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807713e0() {
}

/// Calls the virtual method in slot `+0x68`.
///
/// # Original (untabled)
/// - Address: `0x807713F0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_68_807713f0(this: usize, arg4: u32) -> u32 {
    if arg4 == 0xFFFF_FFFF {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x68) as usize;
    let result = call1(method, this as u32);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80771500` (`d_basesNP`), 52 bytes.
pub unsafe fn create_80771500() -> u32 {
    let result = call1(0x8016_28C0, 0x0006_C510);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_1540usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807717E0` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_0_807717e0(this: usize) {
    write_u32(this, 0x8031_BE20);
    write_u32(this + 0xC, 0);
    write_u32(this + 0x10, 0);
    write_u32(this + 0x14, 0);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80771860` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_0_80771860(this: usize) {
    write_u32(this, platform::rel(0x8081_7324u32));
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80771920` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_80771920(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(0x8042_A18C, 0);
        call4(0x802D_CA98, arg3.wrapping_add(0x0005_C7F4), platform::rel(0x8077_18B0u32), 0x3F08, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x3394), 0x800F_3500, 0x0001_6518, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x1A0), 0x800E_E2B0, 0xBF8, 4);
        call2(0x8006_9060, arg3.wrapping_add(0x184), 0xFFFF_FFFF);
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

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80771D20` (`d_basesNP`), 120 bytes.
pub unsafe fn run_member_80771d20(this: usize) -> u32 {
    let field_3378 = read_u32(this + 0x3378);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_3378.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F398u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_F398u32));
    let field_338c = read_u32(this + 0x338C);
    call1(0x800E_FC70, ((this as u32).wrapping_add(field_338c.wrapping_mul(0xBF8))).wrapping_add(0x1A0));
    call1(platform::rel(0x8077_5BB0usize), this as u32);
    let field_338c_2 = read_u32(this + 0x338C);
    call1(0x800E_FB50, ((this as u32).wrapping_add(field_338c_2.wrapping_mul(0xBF8))).wrapping_add(0x1A0));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80771DA0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800f2470_80771da0(this: usize) -> u32 {
    let field_6c440 = read_u32(this + 0x0006_C440);
    call2(0x800F_2470, field_6c440, (this + 0x0007_0000) as u32);
    let field_338c = read_u32(this + 0x338C);
    call1(0x800E_FE10, ((this as u32).wrapping_add(field_338c.wrapping_mul(0xBF8))).wrapping_add(0x1A0));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80771DF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80771df0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x3378`.
///
/// # Original (untabled)
/// - Address: `0x80771E00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3378_80771e00(this: usize) {
    write_u32(this + 0x3378, 0);
}

/// Writes fixed values, starting at `+0x3378`.
///
/// # Original (untabled)
/// - Address: `0x80771E10` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_3378_80771e10(this: usize) {
    write_u32(this + 0x3378, 1);
}

/// Calls `0x800F87E0`.
///
/// # Original (untabled)
/// - Address: `0x80772D30` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f87e0_80772d30(this: usize) -> u32 {
    let result = call1(0x800F_87E0, this as u32);
    let chosen: u32;
    if result != 0 {
        chosen = 0xFFFF_FFFF;
    } else {
        let object_688 = read_u32(this + 0x688) as usize;
        let field_8 = read_u32(object_688 + 8);
        chosen = field_8;
    }
    chosen
}

/// Calls `0x800F71C0`.
///
/// # Original (untabled)
/// - Address: `0x80772D80` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800f71c0_80772d80(arg3: u32) -> u32 {
    let result = call1(0x800F_71C0, arg3.wrapping_add(0x184));
    result
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80775FD0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80775fd0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F470usize));
    let global_2 = read_f32(platform::rel(0x807C_F474usize));
    let global_3 = read_f32(platform::rel(0x807C_F478usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_705Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_7068usize), global);
    write_f32(platform::rel(0x8081_706Cusize), global_2);
    write_f32(platform::rel(0x8081_7070usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_6060u32), platform::rel(0x8083_2900u32), platform::rel(0x8081_7050u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_290Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80776060` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80776060() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7050u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80776080` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80776080() -> u32 {
    let result = call1(0x8016_28C0, 0x1C8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_60B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80776100` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8016a340_80776100(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x1A0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x184), 0xFFFF_FFFF);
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807761A0` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_807762b0_807761a0(arg3: u32) -> u32 {
    call1(platform::rel(0x8077_62B0usize), arg3);
    call1(platform::rel(0x8077_6360usize), arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807761E0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_801015e0_807761e0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let object_1a0 = read_u32(this + 0x1A0) as usize;
    let method = read_u32(object_1a0 + 0x1C) as usize;
    call1(method, (this + 0x1A0) as u32);
    call1(platform::rel(0x8077_6390usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80776260` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_14_80776260(this: usize) -> u32 {
    let field_1ac = u32::from(read_u8(this + 0x1AC));
    if field_1ac != 0 {
        let object_1a0 = read_u32(this + 0x1A0) as usize;
        let method = read_u32(object_1a0 + 0x14) as usize;
        call1(method, (this + 0x1A0) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807762A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807762a0() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80776670` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80776670() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F494usize));
    let global_2 = read_f32(platform::rel(0x807C_F498usize));
    let global_3 = read_f32(platform::rel(0x807C_F49Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_738Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_7398usize), global);
    write_f32(platform::rel(0x8081_739Cusize), global_2);
    write_f32(platform::rel(0x8081_73A0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_6700u32), platform::rel(0x8083_2910u32), platform::rel(0x8081_7380u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_291Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80776700` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80776700() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7380u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80776720` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80776720() -> u32 {
    let result = call1(0x8016_28C0, 0x25C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_6750usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807767D0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_807767d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1E4), platform::rel(0x8064_B270u32), 0x38, 2);
        call2(0x8016_9D20, arg3.wrapping_add(0x1A4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x184), 0xFFFF_FFFF);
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
/// - Address: `0x80776880` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_807769f0_80776880(this: usize) -> u32 {
    call1(platform::rel(0x8077_69F0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F4A0usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8077_6B50usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8077_6C00usize), this as u32);
    let global_2 = read_f32(platform::rel(0x807C_F4A4usize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80776900` (`d_basesNP`), 176 bytes.
pub unsafe fn run_member_80776900(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result != 0 {
        let result_2 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method_2 = read_u32(object_60 + 0x60) as usize;
        call3(method_2, this as u32, result_2, field_164);
    } else {
        let field_258 = read_u32(this + 0x258);
        let (member, receiver) =
            ptmf_scall_target(this, Descriptor::new(field_258.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F4A8u32)) as usize));
        call2(member, receiver as u32, platform::rel(0x807C_F4A8u32));
    }
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x1C) as usize;
    call1(method, (this + 0x1A4) as u32);
    call1(platform::rel(0x8077_6B50usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807769E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807769e0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80776C20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80776c20() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x80776C30` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_80776c30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80776D10` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80776d10() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F4C4usize));
    let global_2 = read_f32(platform::rel(0x807C_F4C8usize));
    let global_3 = read_f32(platform::rel(0x807C_F4CCusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_7454usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_7460usize), global);
    write_f32(platform::rel(0x8081_7464usize), global_2);
    write_f32(platform::rel(0x8081_7468usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_6DA0u32), platform::rel(0x8083_2920u32), platform::rel(0x8081_7448u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_292Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80776DA0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80776da0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7448u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80776DC0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80776dc0() -> u32 {
    let result = call1(0x8016_28C0, 0x2BC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_6DF0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80776EA0` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_80167ec0_80776ea0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x290) != 0 {
            call2(0x8016_7EC0, arg3.wrapping_add(0x290), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x1E8), platform::rel(0x8064_B270u32), 0x38, 3);
        call2(0x8016_9D20, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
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

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80777080` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80777080(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80777140` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80777140() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807776D0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807776d0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F4ECusize));
    let global_2 = read_f32(platform::rel(0x807C_F4F0usize));
    let global_3 = read_f32(platform::rel(0x807C_F4F4usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_755Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_7568usize), global);
    write_f32(platform::rel(0x8081_756Cusize), global_2);
    write_f32(platform::rel(0x8081_7570usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_7760u32), platform::rel(0x8083_2930u32), platform::rel(0x8081_7550u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_293Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80777760` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80777760() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7550u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80777780` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80777780() -> u32 {
    let result = call1(0x8016_28C0, 0x508);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_77B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80777A60` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_8015f9f0_80777a60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x4B0) as u32) != 0 {
            if ((this + 0x4B0) as u32) != 0 {
                if ((this + 0x4C8) as u32) != 0 {
                    call2(0x8015_F9F0, (this + 0x4C8) as u32, 0);
                }
            }
        }
        if ((this + 0x388) as u32) != 0 {
            if ((this + 0x388) as u32) != 0 {
                write_u32(this + 0x388, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x388) as u32, 0x8032_9958);
                if ((this + 0x388) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x388) as u32, 0);
                }
            }
        }
        if ((this + 0x260) as u32) != 0 {
            if ((this + 0x260) as u32) != 0 {
                write_u32(this + 0x260, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x260) as u32, 0x8032_9958);
                if ((this + 0x260) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x260) as u32, 0);
                }
            }
        }
        call2(0x8016_76A0, (this + 0x228) as u32, 0xFFFF_FFFF);
        if ((this + 0x1EC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x1EC) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x1AC) as u32, 0xFFFF_FFFF);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80777C30` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_807a7f80_80777c30(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let field_7f830ae4 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F51Cu32))) as usize);
    write_f32(this + 0xB0, field_7f830ae4);
    let object_4b0 = read_u32(this + 0x4B0) as usize;
    let method = read_u32(object_4b0 + 0x10) as usize;
    call2(method, (this + 0x4B0) as u32, (field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F4F8u32)));
    let result_2 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_2 != 0 {
        let result_3 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method_2 = read_u32(object_60 + 0x60) as usize;
        call3(method_2, this as u32, result_3, field_164);
    }
    let object_228 = read_u32(this + 0x228) as usize;
    let method_4 = read_u32(object_228 + 0x14) as usize;
    call1(method_4, (this + 0x228) as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method_3 = read_u32(object_1ac + 0x1C) as usize;
    call1(method_3, (this + 0x1AC) as u32);
    call1(platform::rel(0x8077_7D20usize), this as u32);
    call1(platform::rel(0x8077_89A0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80777D10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80777d10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80777DD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80777dd0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80777DE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80777de0(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Writes fixed values, starting at `+0x504`.
///
/// # Original (untabled)
/// - Address: `0x80777FB0` (`d_basesNP`), 48 bytes.
pub unsafe fn reset_504_80777fb0(this: usize) {
    let field_4 = read_u32(this + 4);
    if field_4 & 0xFF != 1 {
        if field_4 & 0xFF != 2 {
            write_u32(this + 0x504, 0);
            return;
        }
    }
    write_u32(this + 0x504, 1);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807780E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_807780e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807780F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807780f0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807781B0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_807781b0(this: usize) -> u32 {
    let field_4ec = read_u32(this + 0x4EC);
    if field_4ec != 0 {
        return this as u32;
    }
    let field_4f0 = read_u32(this + 0x4F0);
    write_u32(this + 0x4F0, field_4f0.wrapping_sub(1));
    if (field_4f0.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_4b0 = read_u32(this + 0x4B0) as usize;
    let method = read_u32(object_4b0 + 0x18) as usize;
    let result = call2(method, (this + 0x4B0) as u32, platform::rel(0x8083_29E0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807781F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807781f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807782A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807782a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807782B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807782b0() {
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x807782C0` (`d_basesNP`), 92 bytes.
pub unsafe fn call_801680e0_807782c0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_7f830b08 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F4F8u32))) as usize);
    let field_7f830af0 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F510u32))) as usize);
    let field_7f830aa8 = read_u32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F558u32))) as usize);
    let field_7f830ad8 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F528u32))) as usize);
    let field_7f830afc = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F504u32))) as usize);
    write_u32(this + 0x4FC, field_7f830aa8);
    let global = read_f32(platform::rel(0x807C_F584usize));
    write_f32(this + 0x4F4, -field_7f830b08);
    write_f32(this + 0xE0, field_7f830ad8);
    write_f32(this + 0x500, field_7f830afc);
    write_f32(this + 0x4F8, -field_7f830af0);
    write_u32(this + 0x4EC, 1);
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, platform::rel(0x807D_0000u32), field_7f830aa8, (field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F4F8u32)), platform::rel(0x807C_F4F8u32), global, field_7f830afc, field_7f830ad8, -field_7f830b08);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807784A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807784a0() {
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x807784B0` (`d_basesNP`), 76 bytes.
pub unsafe fn call_801680e0_807784b0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_504 = read_u32(this + 0x504);
    let field_7f830af0 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F510u32))) as usize);
    let field_7f830afc = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F504u32))) as usize);
    write_f32(this + 0x4F8, field_7f830af0);
    write_f32(this + 0x500, field_7f830afc);
    if field_504 != 0 {
        write_f32(this + 0x500, field_7f830afc);
        write_f32(this + 0x4F8, -field_7f830af0);
    }
    let global = read_f32(platform::rel(0x807C_F584usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, platform::rel(0x807D_0000u32), platform::rel(0x807C_F4F8u32), global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80778630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80778630() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807786A0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807786a0(this: usize) -> u32 {
    let field_4f0 = read_u32(this + 0x4F0);
    write_u32(this + 0x4F0, field_4f0.wrapping_sub(1));
    if (field_4f0.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let object_4b0 = read_u32(this + 0x4B0) as usize;
    let method = read_u32(object_4b0 + 0x18) as usize;
    let result = call2(method, (this + 0x4B0) as u32, platform::rel(0x8083_2AA0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807786D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807786d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80778750` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80778750() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80778760` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80778760() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80778870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80778870() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80778920` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_80778920(this: usize) -> u32 {
    let object_4b0 = read_u32(this + 0x4B0) as usize;
    let method = read_u32(object_4b0 + 0x18) as usize;
    let result = call2(method, (this + 0x4B0) as u32, platform::rel(0x8083_2B20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80778940` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80778940() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x80778950` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_80778950(this: usize, arg4: u32) -> u32 {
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

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80778AB0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80778ab0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80778AC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80778ac0(this: usize) -> u32 {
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
/// - Address: `0x80778AE0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80778ae0(this: usize) -> u32 {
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
/// - Address: `0x80778B00` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80778b00(this: usize) -> u32 {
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
/// - Address: `0x80778B20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80778b20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80778B30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80778b30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80778B40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80778b40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80778B50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80778b50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80778B60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80778b60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80778B70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80778b70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80778B80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80778b80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80778B90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80778b90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80779360` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80779360() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_77F0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807793E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807793e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80779470` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80779470() -> u32 {
    let result = call1(0x8016_28C0, 0x1B0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_94A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80779500` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8016a340_80779500(arg3: u32, arg4: u32) {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807795A0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_807796c0_807795a0(this: usize) -> u32 {
    call1(platform::rel(0x8077_96C0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F598usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8077_9770usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80779600` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_801015e0_80779600(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    call1(platform::rel(0x8077_9770usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80779680` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80779680(this: usize) -> u32 {
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x14) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807796B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807796b0() -> u32 {
    1
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807798B0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807798b0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7D90u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807798D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807798d0() -> u32 {
    let result = call1(0x8016_28C0, 0x1FC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_9900usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80779980` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802dca98_80779980(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_1f8 = read_u32(this + 0x1F8) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_7F48u32));
        if (object_1f8 as u32) != 0 {
            if (object_1f8 as u32) != 0 {
                let vtable = read_u32(object_1f8) as usize;
                let method = read_u32(vtable + 8) as usize;
                call2(method, object_1f8 as u32, 1);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80779A70` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_802b9210_80779a70(this: usize) -> u32 {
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
    write_u32(this + 0x1F8, result);
    let global = u32::from(read_u8(0x8042_A24D));
    let chosen: u32;
    let chosen_2: u32;
    if global == 5 {
        let global_2 = read_u16(platform::rel(0x807C_F5A8usize)) as i16 as u32;
        write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x807C_F5A8u32));
        let global_3 = read_u16(platform::rel(0x807C_F5AAusize)) as i16 as u32;
        write_u32(result.wrapping_add(4) as usize, global_2.wrapping_sub(1));
        write_u32(result.wrapping_add(8) as usize, global_3);
        chosen = global_2.wrapping_sub(1);
        chosen_2 = platform::rel(0x807C_F5A8u32);
    } else {
        write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x807C_F5ACu32));
        write_u32(result.wrapping_add(4) as usize, 7);
        write_u32(result.wrapping_add(8) as usize, 0);
        chosen = 7;
        chosen_2 = platform::rel(0x807C_F5ACu32);
    }
    call3(platform::rel(0x8077_9CA0usize), this as u32, chosen, chosen_2);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_4 = read_f32(platform::rel(0x807C_F5B0usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8077_9E40usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call1(platform::rel(0x8077_9EF0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80779C60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80779c60(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80779C90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80779c90() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80779FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80779fa0() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x80779FB0` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_80779fb0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8077A030` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8077a030() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F5CCusize));
    let global_2 = read_f32(platform::rel(0x807C_F5D0usize));
    let global_3 = read_f32(platform::rel(0x807C_F5D4usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_7E74usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_7E80usize), global);
    write_f32(platform::rel(0x8081_7E84usize), global_2);
    write_f32(platform::rel(0x8081_7E88usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_A0C0u32), platform::rel(0x8083_2BA0u32), platform::rel(0x8081_7E68u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2BACusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8077A0C0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8077a0c0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_7E68u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8077A0E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8077a0e0() -> u32 {
    let result = call1(0x8016_28C0, 0x204);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_A110usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077A1B0` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_80166a70_8077a1b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x1B8), 0xFFFF_FFFF);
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077A960` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_801015e0_8077a960(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    call1(platform::rel(0x8077_AB80usize), this as u32);
    let object_1b8 = read_u32(this + 0x1B8) as usize;
    let method = read_u32(object_1b8 + 0x14) as usize;
    call1(method, (this + 0x1B8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8077AA20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8077aa20() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8077B030` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8077b030() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F5F4usize));
    let global_2 = read_f32(platform::rel(0x807C_F5F8usize));
    let global_3 = read_f32(platform::rel(0x807C_F5FCusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_806Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_8078usize), global);
    write_f32(platform::rel(0x8081_807Cusize), global_2);
    write_f32(platform::rel(0x8081_8080usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8077_B0C0u32), platform::rel(0x8083_2BC8u32), platform::rel(0x8081_8060u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2BD4usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8077B0C0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8077b0c0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8060u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8077B0E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8077b0e0() -> u32 {
    let result = call1(0x8016_28C0, 0x160);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_B110usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077B160` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_8077b160(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x154), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x138), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x800F_2770, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077B1E0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8077b2b0_8077b1e0(this: usize) -> u32 {
    call1(platform::rel(0x8077_B2B0usize), this as u32);
    call1(platform::rel(0x8077_B360usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F600usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    1
}

/// Calls `0x8077B360`.
///
/// # Original (untabled)
/// - Address: `0x8077B240` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8077b360_8077b240(arg3: u32) -> u32 {
    call1(platform::rel(0x8077_B360usize), arg3);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8077B270` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8077b270(this: usize) -> u32 {
    let object_154 = read_u32(this + 0x154) as usize;
    let method = read_u32(object_154 + 0x14) as usize;
    call1(method, (this + 0x154) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8077B2A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8077b2a0() -> u32 {
    1
}

/// Returns 5.
///
/// # Original (untabled)
/// - Address: `0x8077B410` (`d_basesNP`), 8 bytes.
pub unsafe fn return_5_8077b410() -> u32 {
    5
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8077B420` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8077b420() -> u32 {
    let result = call1(0x8016_28C0, 0x318);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8077_D960usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077CA10` (`d_basesNP`), 664 bytes.
pub unsafe fn step_through_80782050_8077ca10(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A18C);
    if arg5 == 0 {
        let result = call1(platform::rel(0x8078_2050usize), (this + 0x214) as u32);
        let field_0 = read_u32(result as usize);
        write_u32(this + 0x1F8, field_0);
        let field_4 = read_u32(result.wrapping_add(4) as usize);
        write_u32(this + 0x26C, field_4);
    }
    if (arg4 as i32) < (4u32 as i32) {
        let pointer = read_u32(0x8042_A1A0) as usize;
        let field_ac = read_f32(pointer + 0xAC);
        write_f32(this + 0xAC, field_ac);
        let field_b0 = read_f32(pointer + 0xB0);
        write_f32(this + 0xB0, field_b0);
        let field_b4 = read_f32(pointer + 0xB4);
        write_f32(this + 0xB4, field_b4);
        if arg4 != 3 {
            let object_1cc = read_u32(this + 0x1CC) as usize;
            let global_2 = read_u32(0x8042_A27C);
            let object_4 = read_u32(object_1cc + 4) as usize;
            let field_151 = u32::from(read_u8(object_4 + 0x151));
            let field_152 = u32::from(read_u8(object_4 + 0x152));
            call4(0x8010_4FD0, global_2, 2, field_151, field_152);
        } else {
            let object_1cc_2 = read_u32(this + 0x1CC) as usize;
            let global_3 = read_u32(0x8042_A27C);
            let object_4_2 = read_u32(object_1cc_2 + 4) as usize;
            let field_151_2 = u32::from(read_u8(object_4_2 + 0x151));
            let field_152_2 = u32::from(read_u8(object_4_2 + 0x152));
            call4(0x8010_4FD0, global_3, 0, field_151_2, field_152_2);
        }
    }
    let field_1f8 = read_u32(this + 0x1F8);
    call3(0x8010_0200, (stack + 0xC) as u32, global, field_1f8);
    let local_1c = read_f32(stack + 0x14);
    let local_18 = read_f32(stack + 0x10);
    let local_14 = read_f32(stack + 0xC);
    write_f32(stack + 0x18, local_14);
    write_f32(stack + 0x1C, local_18);
    write_f32(stack + 0x20, local_1c);
    let method_call = platform::guest_fn!(0x8016_0E80, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0xAC) as u32, (stack + 0x18) as u32, local_18, local_14);
    call1(0x800F_DC80, this as u32);
    let global_4 = u32::from(read_u8(platform::rel(0x8083_2C04usize)));
    if (global_4 as i8 as u32) == 0 {
        let field_294 = read_u32(this + 0x294);
        write_u32(platform::rel(0x8083_2BE8usize), field_294.wrapping_add(0xF4));
        write_u32(platform::rel(0x8083_2BECusize), field_294.wrapping_add(0xE0));
        write_u32(platform::rel(0x8083_2BF0usize), field_294.wrapping_add(0x108));
        write_u32(platform::rel(0x8083_2BF4usize), field_294.wrapping_add(0x108));
        write_u32(platform::rel(0x8083_2BF8usize), field_294.wrapping_add(0x11C));
        write_u32(platform::rel(0x8083_2BFCusize), field_294.wrapping_add(0x130));
        write_u32(platform::rel(0x8083_2C00usize), field_294.wrapping_add(0x144));
        write_u8(platform::rel(0x8083_2C04usize), 1);
    }
    let field_7f7cd418 = read_u32(((arg4 << 2).wrapping_add(platform::rel(0x8083_2BE8u32))) as usize);
    let result_7 = call1(0x800F_C7F0, platform::rel(0x8083_2BE8u32));
    let chosen: u32;
    if result_7 != 0 {
        let pointer_2 = read_u32(0x8042_9F7C) as usize;
        let field_54 = read_u32(pointer_2 + 0x54);
        let result_8 = call1(0x800F_9840, field_54);
        let chosen_2: u32;
        if result_8 == 5 {
            let field_294_2 = read_u32(this + 0x294);
            chosen_2 = field_294_2.wrapping_add(0x1F8);
        } else {
            chosen_2 = field_7f7cd418;
        }
        chosen = chosen_2;
    } else {
        chosen = field_7f7cd418;
    }
    if arg4 == 3 {
        let global_5 = read_f32(platform::rel(0x807C_F698usize));
        let method_call = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32) -> u32);
        method_call(this as u32, 4, 0xFFFF_FFFF, global_5);
    } else {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x84) as usize;
        let result_10 = call2(method, this as u32, arg4);
        if result_10 != 0 {
            let global_6 = read_f32(platform::rel(0x807C_F698usize));
            let method_call = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32) -> u32);
            method_call(this as u32, 9, 0xFFFF_FFFF, global_6);
        } else {
            let global_7 = read_f32(platform::rel(0x807C_F698usize));
            let method_call = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32) -> u32);
            method_call(this as u32, 0xC, 0xFFFF_FFFF, global_7);
        }
    }
    let pointer_3 = read_u32(0x8042_A1A0) as usize;
    let field_102 = read_u16(pointer_3 + 0x102) as i16 as u32;
    call4(platform::rel(0x8078_0BD0usize), stack as u32, this as u32, (stack + 0x18) as u32, field_102);
    let local_8 = read_f32(stack);
    write_f32(this + 0x1D8, local_8);
    let object_294 = read_u32(this + 0x294) as usize;
    let local_c = read_f32(stack + 4);
    write_f32(this + 0x1DC, local_c);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0x1E0, local_10);
    let result_14 = call1(platform::rel(0x8078_0A40usize), this as u32);
    let field_0_2 = read_u16(chosen as usize) as i16 as u32;
    let field_c = read_f32(chosen.wrapping_add(0xC) as usize);
    let field_18 = read_f32(object_294 + 0x18);
    let field_10 = read_f32(chosen.wrapping_add(0x10) as usize);
    let field_8 = read_u16(chosen.wrapping_add(8) as usize) as i16 as u32;
    let field_4_2 = read_f32(chosen.wrapping_add(4) as usize);
    let method_call = platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_15 = method_call(this as u32, (this + 0x1D8) as u32, field_0_2.wrapping_mul(result_14), field_8, 0x8037_7DE0, field_4_2, (f64::from(field_c) * f64::from(field_18)) as f32, (f64::from(field_10) * f64::from(field_18)) as f32);
    result_15
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077CCB0` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_800f6ab0_8077ccb0(this: usize) -> u32 {
    let result = call1(0x800F_6AB0, this as u32);
    let chosen: u32;
    if result != 0 {
        let field_1dc = read_f32(this + 0x1DC);
        write_f32(this + 0xB0, field_1dc);
        call1(0x800F_6CB0, this as u32);
        write_u32(this + 0x200, 6);
        let object_1cc = read_u32(this + 0x1CC) as usize;
        let field_1f4 = read_u32(this + 0x1F4);
        let object_4 = read_u32(object_1cc + 4) as usize;
        let field_151 = u32::from(read_u8(object_4 + 0x151));
        let field_152 = u32::from(read_u8(object_4 + 0x152));
        call4(platform::rel(0x8079_EE70usize), field_1f4, (this + 0xAC) as u32, field_151, field_152);
        call1(platform::rel(0x8077_E570usize), this as u32);
        let field_1f8 = read_u32(this + 0x1F8);
        write_u32(this + 0x1F4, field_1f8);
        chosen = 1;
    } else {
        let field_b0 = read_f32(this + 0xB0);
        let field_bc = read_f32(this + 0xBC);
        if field_b0 < field_bc {
            let field_1f0 = read_u32(this + 0x1F0);
            if field_1f0 != 6 {
                let global = read_u32(0x8042_A1AC);
                let method_call = platform::guest_fn!(0x8010_1630, fn(u32, f32) -> u32);
                let result_5 = method_call(global, field_b0);
                if result_5 == 3 {
                    let global_2 = read_f32(platform::rel(0x807C_F698usize));
                    let method_call = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32) -> u32);
                    method_call(this as u32, 5, 0xFFFF_FFFF, global_2);
                }
            }
        }
        chosen = 0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077D940` (`d_basesNP`), 32 bytes.
pub unsafe fn step_through_8077e410_8077d940(arg3: u32, arg4: u32) -> u32 {
    if arg4 != 0 {
        let global = read_f32(platform::rel(0x807C_F698usize));
        let method_call = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32) -> u32);
        let result = method_call(arg3, 9, 0xFFFF_FFFF, global);
        return result;
    }
    let result_2 = call1(platform::rel(0x8077_E570usize), arg3);
    result_2
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8077D9E0` (`d_basesNP`), 120 bytes.
pub unsafe fn destroy_8077d9e0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let field_8 = read_u32(this + 8);
        write_u32(this, platform::rel(0x8081_85BCu32));
        if field_8 != 0 {
            call2(0x802B_9290, field_8, platform::rel(0x8081_85BCu32));
            write_u32(this + 8, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, this as u32);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8077DA60` (`d_basesNP`), 124 bytes.
pub unsafe fn destroy_8077da60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            let field_8 = read_u32(this + 8);
            write_u32(this, platform::rel(0x8081_85BCu32));
            if field_8 != 0 {
                call2(0x802B_9290, field_8, platform::rel(0x8081_85BCu32));
                write_u32(this + 8, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077DAE0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_802b9290_8077dae0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x214) as u32) != 0 {
            if ((this + 0x214) as u32) != 0 {
                let field_21c = read_u32(this + 0x21C);
                write_u32(this + 0x214, platform::rel(0x8081_85BCu32));
                if field_21c != 0 {
                    call2(0x802B_9290, field_21c, platform::rel(0x8081_85BCu32));
                    write_u32(this + 0x21C, 0);
                }
            }
        }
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077DBA0` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_8077e150_8077dba0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x208, field_4 & 0xF);
    call1(platform::rel(0x8077_E150usize), this as u32);
    write_u32(this + 0x218, 8);
    write_u32(this + 0x21C, (this + 0x228) as u32);
    let pointer = read_u32(0x8042_A1A0) as usize;
    let pointer_2 = read_u32(0x8042_9F7C) as usize;
    let field_22c = read_u32(pointer + 0x22C);
    write_u32(this + 0x1F4, field_22c);
    write_u32(this + 0x1FC, field_22c);
    write_u32(this + 0x1F8, field_22c);
    let field_54 = read_u32(pointer_2 + 0x54);
    call2(0x800F_9840, field_54, pointer_2 as u32);
    call2(platform::rel(0x8078_0BB0usize), stack as u32, this as u32);
    let local_8 = read_f32(stack);
    write_f32(this + 0xAC, local_8);
    let global = read_f32(platform::rel(0x807C_F698usize));
    let local_c = read_f32(stack + 4);
    write_f32(this + 0xB0, local_c);
    let global_2 = read_f32(platform::rel(0x807C_F69Cusize));
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xB4, local_10);
    write_u32(this + 0x1AC, 0xFFFF_FFFF);
    write_u32(this + 0x1B0, 0xFFFF_FFFF);
    write_f32(this + 0x128, local_8);
    write_f32(this + 0x12C, local_c);
    write_f32(this + 0x130, local_10);
    write_f32(this + 0x134, global);
    write_u32(this + 0x2D4, 0xFFFF_FFFF);
    write_u8(this + 0x2A4, 0);
    write_u32(this + 0x2D8, 2);
    write_u8(this + 0x268, 0);
    write_f32(this + 0x310, global_2);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077E030` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_800d7020_8077e030(this: usize) -> u32 {
    let field_1cc = read_u32(this + 0x1CC);
    call1(0x800D_7020, field_1cc);
    let field_1a8 = u32::from(read_u8(this + 0x1A8));
    if field_1a8 != 0 {
        let object_294 = read_u32(this + 0x294) as usize;
        let global = read_f32(platform::rel(0x807C_F76Cusize));
        let field_18 = read_f32(object_294 + 0x18);
        let field_dc = read_f32(this + 0xDC);
        if field_dc > (f64::from(global) * f64::from(field_18)) as f32 {
            let method_call = platform::guest_fn!(0x800F_6920, fn(u32, u32, f32, f32) -> u32);
            method_call(this as u32, 1, global, field_dc);
        }
    }
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077E8B0` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_807811c0_8077e8b0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_210 = read_u32(this + 0x210);
    if (field_210 as i32) > 0 {
        write_u32(this + 0x210, field_210.wrapping_sub(1));
    }
    let field_210_2 = read_u32(this + 0x210);
    let chosen: u32;
    if field_210_2 == 0 {
        let field_20c = u32::from(read_u8(this + 0x20C));
        if field_20c != 0 {
            let result = call2(platform::rel(0x8078_11C0usize), this as u32, field_210);
            if result == 0 {
                let field_20c_2 = u32::from(read_u8(this + 0x20C));
                let chosen_2: u32;
                if field_20c_2 == 1 {
                    let result_2 = call1(platform::rel(0x8078_11C0usize), this as u32);
                    if result_2 == 0 {
                        let field_26c = read_u32(this + 0x26C);
                        if field_26c == 0 {
                            let result_3 = call1(platform::rel(0x8077_E9D0usize), this as u32);
                            return result_3;
                        }
                        if field_26c == 1 {
                            let field_1f8 = read_u32(this + 0x1F8);
                            let global = read_u32(0x8042_A18C);
                            call3(0x8010_0200, (stack + 0x18) as u32, global, field_1f8);
                            let local_28 = read_f32(stack + 0x20);
                            let local_24 = read_f32(stack + 0x1C);
                            let local_20 = read_f32(stack + 0x18);
                            write_f32(stack + 0xC, local_20);
                            write_f32(stack + 0x10, local_24);
                            write_f32(stack + 0x14, local_28);
                            let method_call = platform::guest_fn!(platform::rel(0x8077_EDE0usize), fn(u32, u32, f32, f32) -> u32);
                            let result_5 = method_call(this as u32, (stack + 0xC) as u32, local_24, local_20);
                            return result_5;
                        }
                        if field_26c == 2 {
                            let field_1f8_2 = read_u32(this + 0x1F8);
                            write_u32(this + 0x1F4, field_1f8_2);
                            let result_6 = call2(platform::rel(0x8078_0BB0usize), stack as u32, this as u32);
                            let local_8 = read_f32(stack);
                            write_f32(this + 0xAC, local_8);
                            let local_c = read_f32(stack + 4);
                            write_f32(this + 0xB0, local_c);
                            let local_10 = read_f32(stack + 8);
                            write_f32(this + 0xB4, local_10);
                            return result_6;
                        }
                    }
                    chosen_2 = result_2;
                } else {
                    chosen_2 = result;
                }
                return chosen_2;
            }
        }
        let result_7 = call1(platform::rel(0x8077_FB20usize), this as u32);
        chosen = result_7;
    } else {
        let field_20c_3 = u32::from(read_u8(this + 0x20C));
        let chosen_3: u32;
        if field_20c_3 == 1 {
            let result_8 = call2(platform::rel(0x8078_11C0usize), this as u32, field_210);
            if result_8 == 0 {
                let field_26c_2 = read_u32(this + 0x26C);
                if field_26c_2 == 0 {
                    let result_9 = call1(platform::rel(0x8077_E9D0usize), this as u32);
                    return result_9;
                }
                if field_26c_2 == 1 {
                    let field_1f8_3 = read_u32(this + 0x1F8);
                    let global_2 = read_u32(0x8042_A18C);
                    call3(0x8010_0200, (stack + 0x18) as u32, global_2, field_1f8_3);
                    let local_28_2 = read_f32(stack + 0x20);
                    let local_24_2 = read_f32(stack + 0x1C);
                    let local_20_2 = read_f32(stack + 0x18);
                    write_f32(stack + 0xC, local_20_2);
                    write_f32(stack + 0x10, local_24_2);
                    write_f32(stack + 0x14, local_28_2);
                    let method_call = platform::guest_fn!(platform::rel(0x8077_EDE0usize), fn(u32, u32, f32, f32) -> u32);
                    let result_11 = method_call(this as u32, (stack + 0xC) as u32, local_24_2, local_20_2);
                    return result_11;
                }
                if field_26c_2 == 2 {
                    let field_1f8_4 = read_u32(this + 0x1F8);
                    write_u32(this + 0x1F4, field_1f8_4);
                    let result_12 = call2(platform::rel(0x8078_0BB0usize), stack as u32, this as u32);
                    let local_8_2 = read_f32(stack);
                    write_f32(this + 0xAC, local_8_2);
                    let local_c_2 = read_f32(stack + 4);
                    write_f32(this + 0xB0, local_c_2);
                    let local_10_2 = read_f32(stack + 8);
                    write_f32(this + 0xB4, local_10_2);
                    return result_12;
                }
            }
            chosen_3 = result_8;
        } else {
            chosen_3 = this as u32;
        }
        chosen = chosen_3;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077F320` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_80160d10_8077f320(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_2b8 = read_u32(this + 0x2B8);
    write_u32(this + 0x2B8, field_2b8.wrapping_sub(1));
    let chosen: u32;
    if (field_2b8.wrapping_sub(1) as i32) < 0 {
        let field_e4 = read_f32(this + 0xE4);
        let pointer = read_u32(0x8042_A1A0) as usize;
        let field_e0 = read_f32(this + 0xE0);
        let field_298 = read_f32(pointer + 0x298);
        let field_dc = read_f32(this + 0xDC);
        let object_294 = read_u32(this + 0x294) as usize;
        write_f32(this + 0xE4, (f64::from(field_e4) * f64::from(field_298)) as f32);
        write_f32(this + 0xDC, (f64::from(field_dc) * f64::from(field_298)) as f32);
        write_f32(this + 0xE0, (f64::from(field_e0) * f64::from(field_298)) as f32);
        write_f32(stack, (f64::from(field_dc) * f64::from(field_298)) as f32);
        let field_c0 = read_f32(object_294 + 0xC0);
        write_f32(stack + 4, (f64::from(field_e0) * f64::from(field_298)) as f32);
        write_f32(stack + 8, (f64::from(field_e4) * f64::from(field_298)) as f32);
        let method_call = platform::guest_fn!(0x8016_0D10, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
        let result = method_call((this + 0xAC) as u32, (this + 0x2AC) as u32, object_294 as u32, field_c0, (f64::from(field_e4) * f64::from(field_298)) as f32, (f64::from(field_e0) * f64::from(field_298)) as f32, field_298);
        let chosen_2: u32;
        if result != 0 {
            let result_2 = call1(platform::rel(0x8077_FD50usize), this as u32);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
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
/// - Address: `0x8077FD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8077fd70() {
}

/// Runs 36 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8077FDD0` (`d_basesNP`), 568 bytes.
pub unsafe fn step_through_80100200_8077fdd0(this: usize) -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A18C);
    let field_1f8 = read_u32(this + 0x1F8);
    call3(0x8010_0200, (stack + 0x54) as u32, global, field_1f8);
    let local_64 = read_f32(stack + 0x5C);
    let local_60 = read_f32(stack + 0x58);
    let local_5c = read_f32(stack + 0x54);
    write_f32(stack + 0x90, local_5c);
    write_f32(stack + 0x94, local_60);
    write_f32(stack + 0x98, local_64);
    let method_call = platform::guest_fn!(platform::rel(0x8078_0FA0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, local_60, local_5c);
    call1(0x8006_CC00, this as u32);
    call1(0x8006_CD40, this as u32);
    call1(platform::rel(0x8078_11B0usize), this as u32);
    let field_1f8_2 = read_u32(this + 0x1F8);
    call3(0x8010_0200, (stack + 0x48) as u32, global, field_1f8_2);
    let local_58 = read_f32(stack + 0x50);
    let local_54 = read_f32(stack + 0x4C);
    let local_50 = read_f32(stack + 0x48);
    write_f32(stack + 0x84, local_50);
    write_f32(stack + 0x88, local_54);
    write_f32(stack + 0x8C, local_58);
    let field_1f4 = read_u32(this + 0x1F4);
    let method_call = platform::guest_fn!(0x8010_0200, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x3C) as u32, global, field_1f4, local_54, local_50);
    let local_4c = read_f32(stack + 0x44);
    let local_48 = read_f32(stack + 0x40);
    let local_44 = read_f32(stack + 0x3C);
    write_f32(stack + 0x78, local_44);
    write_f32(stack + 0x7C, local_48);
    write_f32(stack + 0x80, local_4c);
    let field_200 = read_u32(this + 0x200);
    let method_call = platform::guest_fn!(0x800F_6CD0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0x78) as u32, (stack + 0x84) as u32, field_200, local_48, local_44);
    let field_b4 = read_f32(this + 0xB4);
    let local_a0 = read_f32(stack + 0x98);
    let field_b0 = read_f32(this + 0xB0);
    let local_9c = read_f32(stack + 0x94);
    let field_ac = read_f32(this + 0xAC);
    let local_98 = read_f32(stack + 0x90);
    write_f32(stack + 0x38, fsubs(f64::from(field_b4), f64::from(local_a0)));
    write_f32(stack + 0x34, fsubs(f64::from(field_b0), f64::from(local_9c)));
    write_f32(stack + 0x30, fsubs(f64::from(field_ac), f64::from(local_98)));
    let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, f32, f32, f32, f32) -> f32);
    let result_9 = method_call((stack + 0x30) as u32, field_ac, fsubs(f64::from(field_b0), f64::from(local_9c)), field_b0, fsubs(f64::from(field_b4), f64::from(local_a0)));
    let method_call = platform::guest_fn!(platform::rel(0x8078_12E0usize), fn(u32) -> f32);
    let result_10 = method_call(this as u32);
    let chosen: u32;
    if result_9 < result_10 {
        let result_11 = call1(platform::rel(0x8078_11D0usize), this as u32);
        if result_11 == 0 {
            let field_220 = read_u32(this + 0x220);
            let chosen_2: u32;
            if field_220 == 0 {
                let result_12 = call1(platform::rel(0x8078_19B0usize), this as u32);
                if result_12 == 0 {
                    let field_b4_2 = read_f32(this + 0xB4);
                    let global_2 = read_f32(platform::rel(0x807C_F698usize));
                    let field_ac_2 = read_f32(this + 0xAC);
                    let local_a0_2 = read_f32(stack + 0x98);
                    let local_98_2 = read_f32(stack + 0x90);
                    write_f32(stack + 0x6C, field_ac_2);
                    let field_200_2 = read_u32(this + 0x200);
                    write_f32(stack + 0x1C, global_2);
                    write_f32(stack + 0x2C, field_b4_2);
                    write_f32(stack + 0x60, local_98_2);
                    write_f32(stack + 4, global_2);
                    write_f32(stack + 0x14, local_a0_2);
                    let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
                    let result_13 = method_call(this as u32, (stack + 0x90) as u32, field_200_2, field_ac_2, field_b4_2, local_98_2, local_a0_2);
                    let chosen_3: u32;
                    if result_13 != 0 {
                        let local_98_3 = read_f32(stack + 0x90);
                        write_f32(this + 0xAC, local_98_3);
                        let field_220_2 = read_u32(this + 0x220);
                        let local_9c_2 = read_f32(stack + 0x94);
                        write_f32(this + 0xB0, local_9c_2);
                        let field_1f4_2 = read_u32(this + 0x1F4);
                        let local_a0_3 = read_f32(stack + 0x98);
                        let field_1f8_3 = read_u32(this + 0x1F8);
                        write_f32(this + 0xB4, local_a0_3);
                        write_u32(this + 0x1FC, field_1f4_2);
                        write_u32(this + 0x1F4, field_1f8_3);
                        let chosen_4: u32;
                        if field_220_2 != 0 {
                            let result_14 = call1(platform::rel(0x8077_E760usize), this as u32);
                            chosen_4 = result_14;
                        } else {
                            let result_15 = call1(platform::rel(0x8077_F910usize), this as u32);
                            chosen_4 = result_15;
                        }
                        chosen_3 = chosen_4;
                    } else {
                        chosen_3 = result_13;
                    }
                    return chosen_3;
                }
                let result_16 = call1(platform::rel(0x8077_F910usize), this as u32);
                chosen_2 = result_16;
            } else {
                let field_b4_3 = read_f32(this + 0xB4);
                let global_3 = read_f32(platform::rel(0x807C_F698usize));
                let field_ac_3 = read_f32(this + 0xAC);
                let local_a0_4 = read_f32(stack + 0x98);
                let local_98_4 = read_f32(stack + 0x90);
                write_f32(stack + 0x6C, field_ac_3);
                let field_200_3 = read_u32(this + 0x200);
                write_f32(stack + 0x1C, global_3);
                write_f32(stack + 0x2C, field_b4_3);
                write_f32(stack + 0x60, local_98_4);
                write_f32(stack + 4, global_3);
                write_f32(stack + 0x14, local_a0_4);
                let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_17 = method_call(this as u32, (stack + 0x90) as u32, field_200_3, field_ac_3, field_b4_3, local_98_4, local_a0_4);
                let chosen_5: u32;
                if result_17 != 0 {
                    let local_98_5 = read_f32(stack + 0x90);
                    write_f32(this + 0xAC, local_98_5);
                    let field_220_3 = read_u32(this + 0x220);
                    let local_9c_3 = read_f32(stack + 0x94);
                    write_f32(this + 0xB0, local_9c_3);
                    let field_1f4_3 = read_u32(this + 0x1F4);
                    let local_a0_5 = read_f32(stack + 0x98);
                    let field_1f8_4 = read_u32(this + 0x1F8);
                    write_f32(this + 0xB4, local_a0_5);
                    write_u32(this + 0x1FC, field_1f4_3);
                    write_u32(this + 0x1F4, field_1f8_4);
                    let chosen_6: u32;
                    if field_220_3 != 0 {
                        let result_18 = call1(platform::rel(0x8077_E760usize), this as u32);
                        chosen_6 = result_18;
                    } else {
                        let result_19 = call1(platform::rel(0x8077_F910usize), this as u32);
                        chosen_6 = result_19;
                    }
                    chosen_5 = chosen_6;
                } else {
                    chosen_5 = result_17;
                }
                chosen_2 = chosen_5;
            }
            return chosen_2;
        }
        let field_220_4 = read_u32(this + 0x220);
        if field_220_4 != 0 {
            let field_220_5 = read_u32(this + 0x220);
            let chosen_7: u32;
            if field_220_5 == 0 {
                let result_20 = call1(platform::rel(0x8078_19B0usize), this as u32);
                if result_20 == 0 {
                    let field_b4_4 = read_f32(this + 0xB4);
                    let global_4 = read_f32(platform::rel(0x807C_F698usize));
                    let field_ac_4 = read_f32(this + 0xAC);
                    let local_a0_6 = read_f32(stack + 0x98);
                    let local_98_6 = read_f32(stack + 0x90);
                    write_f32(stack + 0x6C, field_ac_4);
                    let field_200_4 = read_u32(this + 0x200);
                    write_f32(stack + 0x1C, global_4);
                    write_f32(stack + 0x2C, field_b4_4);
                    write_f32(stack + 0x60, local_98_6);
                    write_f32(stack + 4, global_4);
                    write_f32(stack + 0x14, local_a0_6);
                    let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
                    let result_21 = method_call(this as u32, (stack + 0x90) as u32, field_200_4, field_ac_4, field_b4_4, local_98_6, local_a0_6);
                    let chosen_8: u32;
                    if result_21 != 0 {
                        let local_98_7 = read_f32(stack + 0x90);
                        write_f32(this + 0xAC, local_98_7);
                        let field_220_6 = read_u32(this + 0x220);
                        let local_9c_4 = read_f32(stack + 0x94);
                        write_f32(this + 0xB0, local_9c_4);
                        let field_1f4_4 = read_u32(this + 0x1F4);
                        let local_a0_7 = read_f32(stack + 0x98);
                        let field_1f8_5 = read_u32(this + 0x1F8);
                        write_f32(this + 0xB4, local_a0_7);
                        write_u32(this + 0x1FC, field_1f4_4);
                        write_u32(this + 0x1F4, field_1f8_5);
                        let chosen_9: u32;
                        if field_220_6 != 0 {
                            let result_22 = call1(platform::rel(0x8077_E760usize), this as u32);
                            chosen_9 = result_22;
                        } else {
                            let result_23 = call1(platform::rel(0x8077_F910usize), this as u32);
                            chosen_9 = result_23;
                        }
                        chosen_8 = chosen_9;
                    } else {
                        chosen_8 = result_21;
                    }
                    return chosen_8;
                }
                let result_24 = call1(platform::rel(0x8077_F910usize), this as u32);
                chosen_7 = result_24;
            } else {
                let field_b4_5 = read_f32(this + 0xB4);
                let global_5 = read_f32(platform::rel(0x807C_F698usize));
                let field_ac_5 = read_f32(this + 0xAC);
                let local_a0_8 = read_f32(stack + 0x98);
                let local_98_8 = read_f32(stack + 0x90);
                write_f32(stack + 0x6C, field_ac_5);
                let field_200_5 = read_u32(this + 0x200);
                write_f32(stack + 0x1C, global_5);
                write_f32(stack + 0x2C, field_b4_5);
                write_f32(stack + 0x60, local_98_8);
                write_f32(stack + 4, global_5);
                write_f32(stack + 0x14, local_a0_8);
                let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_25 = method_call(this as u32, (stack + 0x90) as u32, field_200_5, field_ac_5, field_b4_5, local_98_8, local_a0_8);
                let chosen_10: u32;
                if result_25 != 0 {
                    let local_98_9 = read_f32(stack + 0x90);
                    write_f32(this + 0xAC, local_98_9);
                    let field_220_7 = read_u32(this + 0x220);
                    let local_9c_5 = read_f32(stack + 0x94);
                    write_f32(this + 0xB0, local_9c_5);
                    let field_1f4_5 = read_u32(this + 0x1F4);
                    let local_a0_9 = read_f32(stack + 0x98);
                    let field_1f8_6 = read_u32(this + 0x1F8);
                    write_f32(this + 0xB4, local_a0_9);
                    write_u32(this + 0x1FC, field_1f4_5);
                    write_u32(this + 0x1F4, field_1f8_6);
                    let chosen_11: u32;
                    if field_220_7 != 0 {
                        let result_26 = call1(platform::rel(0x8077_E760usize), this as u32);
                        chosen_11 = result_26;
                    } else {
                        let result_27 = call1(platform::rel(0x8077_F910usize), this as u32);
                        chosen_11 = result_27;
                    }
                    chosen_10 = chosen_11;
                } else {
                    chosen_10 = result_25;
                }
                chosen_7 = chosen_10;
            }
            return chosen_7;
        }
        let field_1f4_6 = read_u32(this + 0x1F4);
        let field_1f8_7 = read_u32(this + 0x1F8);
        write_u32(this + 0x1FC, field_1f4_6);
        write_u32(this + 0x1F4, field_1f8_7);
        let result_28 = call2(platform::rel(0x8078_0010usize), this as u32, field_1f4_6);
        chosen = result_28;
    } else {
        let field_220_8 = read_u32(this + 0x220);
        let chosen_12: u32;
        if field_220_8 == 0 {
            let result_29 = call1(platform::rel(0x8078_19B0usize), this as u32);
            if result_29 == 0 {
                let field_b4_6 = read_f32(this + 0xB4);
                let global_6 = read_f32(platform::rel(0x807C_F698usize));
                let field_ac_6 = read_f32(this + 0xAC);
                let local_a0_10 = read_f32(stack + 0x98);
                let local_98_10 = read_f32(stack + 0x90);
                write_f32(stack + 0x6C, field_ac_6);
                let field_200_6 = read_u32(this + 0x200);
                write_f32(stack + 0x1C, global_6);
                write_f32(stack + 0x2C, field_b4_6);
                write_f32(stack + 0x60, local_98_10);
                write_f32(stack + 4, global_6);
                write_f32(stack + 0x14, local_a0_10);
                let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
                let result_30 = method_call(this as u32, (stack + 0x90) as u32, field_200_6, field_ac_6, field_b4_6, local_98_10, local_a0_10);
                let chosen_13: u32;
                if result_30 != 0 {
                    let local_98_11 = read_f32(stack + 0x90);
                    write_f32(this + 0xAC, local_98_11);
                    let field_220_9 = read_u32(this + 0x220);
                    let local_9c_6 = read_f32(stack + 0x94);
                    write_f32(this + 0xB0, local_9c_6);
                    let field_1f4_7 = read_u32(this + 0x1F4);
                    let local_a0_11 = read_f32(stack + 0x98);
                    let field_1f8_8 = read_u32(this + 0x1F8);
                    write_f32(this + 0xB4, local_a0_11);
                    write_u32(this + 0x1FC, field_1f4_7);
                    write_u32(this + 0x1F4, field_1f8_8);
                    let chosen_14: u32;
                    if field_220_9 != 0 {
                        let result_31 = call1(platform::rel(0x8077_E760usize), this as u32);
                        chosen_14 = result_31;
                    } else {
                        let result_32 = call1(platform::rel(0x8077_F910usize), this as u32);
                        chosen_14 = result_32;
                    }
                    chosen_13 = chosen_14;
                } else {
                    chosen_13 = result_30;
                }
                return chosen_13;
            }
            let result_33 = call1(platform::rel(0x8077_F910usize), this as u32);
            chosen_12 = result_33;
        } else {
            let field_b4_7 = read_f32(this + 0xB4);
            let global_7 = read_f32(platform::rel(0x807C_F698usize));
            let field_ac_7 = read_f32(this + 0xAC);
            let local_a0_12 = read_f32(stack + 0x98);
            let local_98_12 = read_f32(stack + 0x90);
            write_f32(stack + 0x6C, field_ac_7);
            let field_200_7 = read_u32(this + 0x200);
            write_f32(stack + 0x1C, global_7);
            write_f32(stack + 0x2C, field_b4_7);
            write_f32(stack + 0x60, local_98_12);
            write_f32(stack + 4, global_7);
            write_f32(stack + 0x14, local_a0_12);
            let method_call = platform::guest_fn!(0x800F_DB30, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
            let result_34 = method_call(this as u32, (stack + 0x90) as u32, field_200_7, field_ac_7, field_b4_7, local_98_12, local_a0_12);
            let chosen_15: u32;
            if result_34 != 0 {
                let local_98_13 = read_f32(stack + 0x90);
                write_f32(this + 0xAC, local_98_13);
                let field_220_10 = read_u32(this + 0x220);
                let local_9c_7 = read_f32(stack + 0x94);
                write_f32(this + 0xB0, local_9c_7);
                let field_1f4_8 = read_u32(this + 0x1F4);
                let local_a0_13 = read_f32(stack + 0x98);
                let field_1f8_9 = read_u32(this + 0x1F8);
                write_f32(this + 0xB4, local_a0_13);
                write_u32(this + 0x1FC, field_1f4_8);
                write_u32(this + 0x1F4, field_1f8_9);
                let chosen_16: u32;
                if field_220_10 != 0 {
                    let result_35 = call1(platform::rel(0x8077_E760usize), this as u32);
                    chosen_16 = result_35;
                } else {
                    let result_36 = call1(platform::rel(0x8077_F910usize), this as u32);
                    chosen_16 = result_36;
                }
                chosen_15 = chosen_16;
            } else {
                chosen_15 = result_34;
            }
            chosen_12 = chosen_15;
        }
        chosen = chosen_12;
    }
    chosen
}

/// Returns 4.
///
/// # Original (untabled)
/// - Address: `0x80781FF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_4_80781ff0() -> u32 {
    4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807820B0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_802b9250_807820b0(this: usize, arg4: u32) -> u32 {
    write_u32(this + 4, arg4);
    let result = call1(0x802B_9250, arg4 << 3);
    write_u32(this + 8, result);
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method, this as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80782180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80782180() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80782190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80782190() {
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807821A0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807821a0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F800usize));
    let global_2 = read_f32(platform::rel(0x807C_F804usize));
    let global_3 = read_f32(platform::rel(0x807C_F808usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_81D4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_81E0usize), global);
    write_f32(platform::rel(0x8081_81E4usize), global_2);
    write_f32(platform::rel(0x8081_81E8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_2230u32), platform::rel(0x8083_2BD8u32), platform::rel(0x8081_81C8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2BE4usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80782230` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80782230() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_81C8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80782250` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80782250() -> u32 {
    let result = call1(0x8016_28C0, 0x218);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_2280usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80782330` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_801676a0_80782330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x1E8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x1B0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x1B0), 0);
        }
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807823F0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_807ba850_807823f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if (field_4 >> 16) & 1 == 0 {
        let result = call1(platform::rel(0x807B_A850usize), this as u32);
        write_u8(this + 0x214, result as u8);
    } else {
        let result_2 = call1(platform::rel(0x807B_A850usize), this as u32);
        if result_2 != 0 {
            write_u8(this + 0x214, 0);
        } else {
            write_u8(this + 0x214, 1);
        }
    }
    call1(platform::rel(0x8078_26B0usize), this as u32);
    let field_214 = u32::from(read_u8(this + 0x214));
    if field_214 != 0 {
        let global = read_f32(platform::rel(0x807C_F810usize));
        let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
        method_call((this + 0x1E8) as u32, 0, global);
        let global_2 = read_f32(platform::rel(0x807C_F810usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x1B0) as u32, global_2);
    } else {
        let global_3 = read_f32(platform::rel(0x807C_F814usize));
        let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
        method_call((this + 0x1E8) as u32, 0, global_3);
        let global_4 = read_f32(platform::rel(0x807C_F814usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x1B0) as u32, global_4);
    }
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_5 = read_f32(platform::rel(0x807C_F818usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_5);
    let method_call = platform::guest_fn!(platform::rel(0x8078_28C0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    1
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807824E0` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_801015e0_807824e0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_3 = read_u32(object_60 + 0x60) as usize;
    let result_2 = call3(method_3, this as u32, result, field_164);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 16) & 1 == 0 {
        let result_3 = call1(platform::rel(0x807B_A850usize), result_2);
        write_u8(this + 0x214, result_3 as u8);
    } else {
        let result_4 = call1(platform::rel(0x807B_A850usize), result_2);
        if result_4 != 0 {
            write_u8(this + 0x214, 0);
        } else {
            write_u8(this + 0x214, 1);
        }
    }
    let field_214 = u32::from(read_u8(this + 0x214));
    if field_214 != 0 {
        let method_call = platform::guest_fn!(0x8016_7B30, fn(u32, u32) -> f32);
        let result_5 = method_call((this + 0x1E8) as u32, 0);
        let global = read_f32(platform::rel(0x807C_F810usize));
        if !(global == result_5) {
            let global_2 = read_u32(0x8042_A26C);
            call6(0x8010_3310, global_2, 0x23, (this + 0x1A4) as u32, platform::rel(0x8081_8618u32), 0, 0);
            let global_3 = read_u32(0x8042_A27C);
            call4(0x8010_5240, global_3, 0x2A, (this + 0xAC) as u32, 1);
        }
        let global_4 = read_f32(platform::rel(0x807C_F810usize));
        let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
        method_call((this + 0x1E8) as u32, 0, global_4);
        let global_5 = read_f32(platform::rel(0x807C_F810usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x1B0) as u32, global_5);
    } else {
        let global_6 = read_f32(platform::rel(0x807C_F814usize));
        let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
        method_call((this + 0x1E8) as u32, 0, global_6);
        let global_7 = read_f32(platform::rel(0x807C_F814usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x1B0) as u32, global_7);
    }
    let field_184 = read_u32(this + 0x184);
    let global_8 = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global_8, field_184, (this + 0xAC) as u32);
    call1(platform::rel(0x8078_28C0usize), this as u32);
    let object_1e8 = read_u32(this + 0x1E8) as usize;
    let method_2 = read_u32(object_1e8 + 0x14) as usize;
    call1(method_2, (this + 0x1E8) as u32);
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x1C) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80782670` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80782670(this: usize) -> u32 {
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x14) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807826A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807826a0() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80782A40` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80782a40() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F820usize));
    let global_2 = read_f32(platform::rel(0x807C_F824usize));
    let global_3 = read_f32(platform::rel(0x807C_F828usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_85F4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_8600usize), global);
    write_f32(platform::rel(0x8081_8604usize), global_2);
    write_f32(platform::rel(0x8081_8608usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_2AD0u32), platform::rel(0x8083_2C08u32), platform::rel(0x8081_85E8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2C14usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80782AD0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80782ad0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_85E8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80782AF0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80782af0() -> u32 {
    let result = call1(0x8016_28C0, 0x454);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_2B20usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80782C00` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80782c00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80782D60` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_802b9210_80782d60(this: usize) -> u32 {
    let result = call1(0x802B_9210, 0x40);
    if result != 0 {
        write_u32(result as usize, platform::rel(0x8081_4A34u32));
        let global = read_f32(platform::rel(0x807C_F830usize));
        write_f32(result.wrapping_add(0xC) as usize, global);
        write_u32(result.wrapping_add(0x20) as usize, 0);
        write_u8(result.wrapping_add(0x28) as usize, 0);
    }
    write_u32(this + 0x434, result);
    write_u32(result.wrapping_add(0x3C) as usize, platform::rel(0x8081_8800u32));
    call2(platform::rel(0x8078_2F60usize), this as u32, platform::rel(0x8081_87A8u32));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_2 = read_f32(platform::rel(0x807C_F834usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x8078_3400usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    write_u8(this + 0x440, 0);
    let global_3 = read_f32(0x8037_7DC8);
    write_f32(this + 0x444, global_3);
    let global_4 = read_f32(0x8037_7DCC);
    write_f32(this + 0x448, global_4);
    let global_5 = read_f32(0x8037_7DD0);
    write_f32(this + 0x44C, global_5);
    call2(platform::rel(0x8078_3300usize), this as u32, 0x8037_7DC8);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80782E40` (`d_basesNP`), 144 bytes.
pub unsafe fn run_member_80782e40(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_424 = read_u32(this + 0x424);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_424.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F838u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_F838u32));
    call1(platform::rel(0x8078_32B0usize), this as u32);
    call1(platform::rel(0x8078_3300usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80782F50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80782f50() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80783530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80783530() {
}

/// Calls `0x801037C0`.
///
/// # Original (untabled)
/// - Address: `0x807835B0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_801037c0_807835b0(this: usize) -> u32 {
    let global = read_u16(platform::rel(0x8081_87CEusize)) as i16 as u32;
    write_u16(this + 0x102, global as u16);
    let field_434 = read_u32(this + 0x434);
    let result = call2(0x8010_37C0, field_434, platform::rel(0x8081_87A8u32));
    result
}

/// Runs 22 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807835D0` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_807839d0_807835d0(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        if arg5 != 0 {
            if arg4 == 0x89 {
                let field_4 = read_u32(this + 4);
                if field_4 & 0xF != 0 {
                    if field_4 & 0xF != 2 {
                        if arg4 == 0x89 {
                            let field_4_2 = read_u32(this + 4);
                            if field_4_2 & 0xF != 0 {
                                if field_4_2 & 0xF != 2 {
                                    let object_60 = read_u32(this + 0x60) as usize;
                                    let method_9 = read_u32(object_60 + 0x68) as usize;
                                    let result = call1(method_9, this as u32);
                                    return result;
                                }
                            }
                            let result_2 = call1(platform::rel(0x8078_39D0usize), this as u32);
                            return result_2;
                        }
                        if arg4 == 0x8B {
                            let field_4_3 = read_u32(this + 4);
                            if field_4_3 & 0xF != 2 {
                                let object_60_2 = read_u32(this + 0x60) as usize;
                                let method_11 = read_u32(object_60_2 + 0x68) as usize;
                                let result_3 = call1(method_11, this as u32);
                                return result_3;
                            }
                            let result_4 = call1(platform::rel(0x8078_3CE0usize), this as u32);
                            return result_4;
                        }
                        let object_60_3 = read_u32(this + 0x60) as usize;
                        let method_3 = read_u32(object_60_3 + 0x68) as usize;
                        let result_5 = call1(method_3, this as u32);
                        return result_5;
                    }
                }
                call1(platform::rel(0x8078_3990usize), this as u32);
                if arg4 == 0x89 {
                    let field_4_4 = read_u32(this + 4);
                    if field_4_4 & 0xF != 0 {
                        if field_4_4 & 0xF != 2 {
                            let object_60_4 = read_u32(this + 0x60) as usize;
                            let method = read_u32(object_60_4 + 0x68) as usize;
                            let result_7 = call1(method, this as u32);
                            return result_7;
                        }
                    }
                    let result_8 = call1(platform::rel(0x8078_39D0usize), this as u32);
                    return result_8;
                }
                if arg4 == 0x8B {
                    let field_4_5 = read_u32(this + 4);
                    if field_4_5 & 0xF != 2 {
                        let object_60_5 = read_u32(this + 0x60) as usize;
                        let method_7 = read_u32(object_60_5 + 0x68) as usize;
                        let result_9 = call1(method_7, this as u32);
                        return result_9;
                    }
                    let result_10 = call1(platform::rel(0x8078_3CE0usize), this as u32);
                    return result_10;
                }
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_12 = read_u32(object_60_6 + 0x68) as usize;
                let result_11 = call1(method_12, this as u32);
                return result_11;
            }
            if arg4 == 0x8B {
                let field_4_6 = read_u32(this + 4);
                if field_4_6 & 0xF == 2 {
                    call1(platform::rel(0x8078_3CD0usize), this as u32);
                }
                if arg4 == 0x89 {
                    let field_4_7 = read_u32(this + 4);
                    if field_4_7 & 0xF != 0 {
                        if field_4_7 & 0xF != 2 {
                            let object_60_7 = read_u32(this + 0x60) as usize;
                            let method_8 = read_u32(object_60_7 + 0x68) as usize;
                            let result_13 = call1(method_8, this as u32);
                            return result_13;
                        }
                    }
                    let result_14 = call1(platform::rel(0x8078_39D0usize), this as u32);
                    return result_14;
                }
                if arg4 == 0x8B {
                    let field_4_8 = read_u32(this + 4);
                    if field_4_8 & 0xF != 2 {
                        let object_60_8 = read_u32(this + 0x60) as usize;
                        let method_4 = read_u32(object_60_8 + 0x68) as usize;
                        let result_15 = call1(method_4, this as u32);
                        return result_15;
                    }
                    let result_16 = call1(platform::rel(0x8078_3CE0usize), this as u32);
                    return result_16;
                }
                let object_60_9 = read_u32(this + 0x60) as usize;
                let method_10 = read_u32(object_60_9 + 0x68) as usize;
                let result_17 = call1(method_10, this as u32);
                return result_17;
            }
        }
        if arg4 == 0x89 {
            let field_4_9 = read_u32(this + 4);
            if field_4_9 & 0xF != 0 {
                if field_4_9 & 0xF != 2 {
                    let object_60_10 = read_u32(this + 0x60) as usize;
                    let method_5 = read_u32(object_60_10 + 0x68) as usize;
                    let result_18 = call1(method_5, this as u32);
                    return result_18;
                }
            }
            let result_19 = call1(platform::rel(0x8078_39D0usize), this as u32);
            return result_19;
        }
        if arg4 == 0x8B {
            let field_4_10 = read_u32(this + 4);
            if field_4_10 & 0xF != 2 {
                let object_60_11 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_11 + 0x68) as usize;
                let result_20 = call1(method_6, this as u32);
                return result_20;
            }
            let result_21 = call1(platform::rel(0x8078_3CE0usize), this as u32);
            return result_21;
        }
        let object_60_12 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_12 + 0x68) as usize;
        let result_22 = call1(method_2, this as u32);
        chosen = result_22;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80783FD0` (`d_basesNP`), 208 bytes.
pub unsafe fn call_80600160_80783fd0() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_F8A0usize));
    let global_3 = read_f32(platform::rel(0x807C_F8A4usize));
    let global_4 = read_f32(platform::rel(0x807C_F8A8usize));
    write_u32(platform::rel(0x8081_8784usize), global);
    write_f32(stack + 0xC, global_2);
    write_f32(stack + 0x10, global_3);
    write_f32(stack + 0x14, global_4);
    write_f32(platform::rel(0x8081_8790usize), global_2);
    write_f32(platform::rel(0x8081_8794usize), global_3);
    write_f32(platform::rel(0x8081_8798usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_40A0u32), platform::rel(0x8083_2C18u32), platform::rel(0x8081_8778u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2C28usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2C24usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_F8ACusize));
        let global_8 = read_f32(platform::rel(0x807C_F830usize));
        write_f32(stack, global_7);
        write_f32(stack + 4, global_7);
        write_f32(stack + 8, global_8);
        write_f32(platform::rel(0x8081_87ACusize), global_7);
        write_f32(platform::rel(0x8081_87B0usize), global_7);
        write_f32(platform::rel(0x8081_87B4usize), global_8);
        write_u8(platform::rel(0x8083_2C28usize), 1);
        chosen = platform::rel(0x8081_87A8u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807840A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807840a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8778u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807840C0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807840c0() -> u32 {
    let result = call1(0x8016_28C0, 0x228);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_40F0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80784170` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_802dca98_80784170(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1E8), platform::rel(0x8064_B270u32), 0x38, 1);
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
/// - Address: `0x80784220` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80784360_80784220(this: usize) -> u32 {
    call1(platform::rel(0x8078_4360usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F8C8usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(platform::rel(0x8078_44D0usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    call2(platform::rel(0x8078_4410usize), this as u32, (this + 0x1A8) as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80784290` (`d_basesNP`), 140 bytes.
pub unsafe fn run_member_80784290(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_224 = read_u32(this + 0x224);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_224.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_F8CCu32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_F8CCu32));
    call2(platform::rel(0x8078_4410usize), this as u32, (this + 0x1A8) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80784320` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80784320(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80784350` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80784350() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80784530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80784530() {
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80784540` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_80784650_80784540(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60 + 0x64) as usize;
        let result = call1(method_4, this as u32);
        let chosen_2: u32;
        if result == 0 {
            if arg5 != 0 {
                if arg4 == 0x59 {
                    call1(platform::rel(0x8078_4650usize), this as u32);
                    if arg4 == 0x59 {
                        let result_3 = call1(platform::rel(0x8078_4740usize), this as u32);
                        return result_3;
                    }
                    if arg4 == 0x8E {
                        let global = read_u32(0x8042_A1A0);
                        let result_4 = call1(platform::rel(0x8079_B260usize), global);
                        if result_4 == 0 {
                            let object_60_2 = read_u32(this + 0x60) as usize;
                            let method = read_u32(object_60_2 + 0x68) as usize;
                            let result_5 = call1(method, this as u32);
                            return result_5;
                        }
                        let result_6 = call1(platform::rel(0x8078_4740usize), this as u32);
                        return result_6;
                    }
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_6 = read_u32(object_60_3 + 0x68) as usize;
                    let result_7 = call1(method_6, this as u32);
                    return result_7;
                }
                if arg4 == 0x8E {
                    let global_2 = read_u32(0x8042_A1A0);
                    let result_8 = call1(platform::rel(0x8079_B260usize), global_2);
                    if result_8 != 0 {
                        call1(platform::rel(0x8078_4650usize), this as u32);
                    }
                    if arg4 == 0x59 {
                        let result_10 = call1(platform::rel(0x8078_4740usize), this as u32);
                        return result_10;
                    }
                    if arg4 == 0x8E {
                        let global_3 = read_u32(0x8042_A1A0);
                        let result_11 = call1(platform::rel(0x8079_B260usize), global_3);
                        if result_11 == 0 {
                            let object_60_4 = read_u32(this + 0x60) as usize;
                            let method_3 = read_u32(object_60_4 + 0x68) as usize;
                            let result_12 = call1(method_3, this as u32);
                            return result_12;
                        }
                        let result_13 = call1(platform::rel(0x8078_4740usize), this as u32);
                        return result_13;
                    }
                    let object_60_5 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60_5 + 0x68) as usize;
                    let result_14 = call1(method_2, this as u32);
                    return result_14;
                }
            }
            if arg4 == 0x59 {
                let result_15 = call1(platform::rel(0x8078_4740usize), this as u32);
                return result_15;
            }
            if arg4 == 0x8E {
                let global_4 = read_u32(0x8042_A1A0);
                let result_16 = call1(platform::rel(0x8079_B260usize), global_4);
                if result_16 == 0 {
                    let object_60_6 = read_u32(this + 0x60) as usize;
                    let method_7 = read_u32(object_60_6 + 0x68) as usize;
                    let result_17 = call1(method_7, this as u32);
                    return result_17;
                }
                let result_18 = call1(platform::rel(0x8078_4740usize), this as u32);
                return result_18;
            }
            let object_60_7 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_7 + 0x68) as usize;
            let result_19 = call1(method_5, this as u32);
            chosen_2 = result_19;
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
/// - Address: `0x807847E0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807847e0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F8E4usize));
    let global_2 = read_f32(platform::rel(0x807C_F8E8usize));
    let global_3 = read_f32(platform::rel(0x807C_F8ECusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_89DCusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_89E8usize), global);
    write_f32(platform::rel(0x8081_89ECusize), global_2);
    write_f32(platform::rel(0x8081_89F0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_4870u32), platform::rel(0x8083_2C30u32), platform::rel(0x8081_89D0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2C3Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80784870` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80784870() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_89D0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80784890` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80784890() -> u32 {
    let result = call1(0x8016_28C0, 0x2D8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_48C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80784970` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_80167ec0_80784970(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x294) != 0 {
            call2(0x8016_7EC0, arg3.wrapping_add(0x294), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x1B4), platform::rel(0x8064_B270u32), 0x38, 4);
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

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80784C30` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80784c30(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80784C60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80784c60() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80785750` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80785750() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F914usize));
    let global_2 = read_f32(platform::rel(0x807C_F918usize));
    let global_3 = read_f32(platform::rel(0x807C_F91Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_8AACusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_8AB8usize), global);
    write_f32(platform::rel(0x8081_8ABCusize), global_2);
    write_f32(platform::rel(0x8081_8AC0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_57E0u32), platform::rel(0x8083_2C40u32), platform::rel(0x8081_8AA0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2C4Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807857E0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807857e0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8AA0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80785800` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80785800() -> u32 {
    let result = call1(0x8016_28C0, 0x1B0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_5830usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785890` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8016a340_80785890(arg3: u32, arg4: u32) {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785930` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80785a50_80785930(this: usize) -> u32 {
    call1(platform::rel(0x8078_5A50usize), this as u32);
    call1(platform::rel(0x8078_5B00usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_F920usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785990` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_801015e0_80785990(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    call1(platform::rel(0x8078_5B00usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80785A10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80785a10(this: usize) -> u32 {
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x14) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80785A40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80785a40() -> u32 {
    1
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80785C40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80785c40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8C90u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80785C60` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80785c60() -> u32 {
    let result = call1(0x8016_28C0, 0x1CC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_5C90usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785CE0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8016a340_80785ce0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x1A0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x184), 0xFFFF_FFFF);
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785D80` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_80785ea0_80785d80(arg3: u32) -> u32 {
    call1(platform::rel(0x8078_5EA0usize), arg3);
    call1(platform::rel(0x8078_6380usize), arg3);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80785DC0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_801015e0_80785dc0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_F930usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let object_1a0 = read_u32(this + 0x1A0) as usize;
    let method_2 = read_u32(object_1a0 + 0x1C) as usize;
    call1(method_2, (this + 0x1A0) as u32);
    call1(platform::rel(0x8078_5F50usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80785E90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80785e90() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80786460` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80786460() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_F950usize));
    let global_2 = read_f32(platform::rel(0x807C_F954usize));
    let global_3 = read_f32(platform::rel(0x807C_F958usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_8D74usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_8D80usize), global);
    write_f32(platform::rel(0x8081_8D84usize), global_2);
    write_f32(platform::rel(0x8081_8D88usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_64F0u32), platform::rel(0x8083_2C60u32), platform::rel(0x8081_8D68u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2C6Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807864F0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807864f0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8D68u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80786510` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80786510() -> u32 {
    let result = call1(0x8016_28C0, 0x518);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_6540usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807867F0` (`d_basesNP`), 400 bytes.
pub unsafe fn step_through_8016d4b0_807867f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_2b4 = read_u32(this + 0x2B4) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_8ED0u32));
        if (object_2b4 as u32) != 0 {
            if (object_2b4 as u32) != 0 {
                let vtable = read_u32(object_2b4) as usize;
                let method_2 = read_u32(vtable + 8) as usize;
                call2(method_2, object_2b4 as u32, 1);
            }
        }
        let object_2b8 = read_u32(this + 0x2B8) as usize;
        if (object_2b8 as u32) != 0 {
            if (object_2b8 as u32) != 0 {
                let vtable_2 = read_u32(object_2b8) as usize;
                let method = read_u32(vtable_2 + 8) as usize;
                call2(method, object_2b8 as u32, 1);
            }
        }
        if ((this + 0x3E4) as u32) != 0 {
            write_u32(this + 0x3E4, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x3E4) as u32, 0x8032_9958);
            if ((this + 0x3E4) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x3E4) as u32, 0);
            }
        }
        if ((this + 0x2BC) as u32) != 0 {
            write_u32(this + 0x2BC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x2BC) as u32, 0x8032_9958);
            if ((this + 0x2BC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x2BC) as u32, 0);
            }
        }
        if ((this + 0x260) as u32) != 0 {
            if ((this + 0x260) as u32) != 0 {
                if ((this + 0x278) as u32) != 0 {
                    call2(0x8015_F9F0, (this + 0x278) as u32, 0);
                }
            }
        }
        call2(0x8016_76A0, (this + 0x228) as u32, 0xFFFF_FFFF);
        if ((this + 0x1EC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x1EC) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x1AC) as u32, 0xFFFF_FFFF);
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

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80786AF0` (`d_basesNP`), 256 bytes.
pub unsafe fn step_through_80787330_80786af0(this: usize) -> u32 {
    let object_2b4 = read_u32(this + 0x2B4) as usize;
    let vtable = read_u32(object_2b4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    call1(method, object_2b4 as u32);
    call1(platform::rel(0x8078_7330usize), this as u32);
    call1(platform::rel(0x8078_73A0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let field_258 = read_f32(this + 0x258);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let field_7f830658 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F9A8u32))) as usize);
    write_f32(this + 0xDC, field_7f830658);
    write_f32(this + 0xE4, field_7f830658);
    write_f32(this + 0xB0, field_258);
    let object_260 = read_u32(this + 0x260) as usize;
    let method_2 = read_u32(object_260 + 0x10) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
    method_call((this + 0x260) as u32, field_7f830658);
    let result_5 = call1(platform::rel(0x807A_7F80usize), pointer as u32);
    if result_5 != 0 {
        let result_6 = call1(0x8010_15E0, pointer as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let field_164 = u32::from(read_u8(pointer + 0x164));
        let method_3 = read_u32(object_60 + 0x60) as usize;
        call3(method_3, this as u32, result_6, field_164);
    }
    let object_228 = read_u32(this + 0x228) as usize;
    let method_4 = read_u32(object_228 + 0x14) as usize;
    call1(method_4, (this + 0x228) as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method_5 = read_u32(object_1ac + 0x1C) as usize;
    call1(method_5, (this + 0x1AC) as u32);
    call1(platform::rel(0x8078_6C00usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80786BF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80786bf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80786CB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80786cb0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80786CC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80786cc0(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787290() {
}

/// Calls `0x8016A150`.
///
/// # Original (untabled)
/// - Address: `0x807872A0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_8016a150_807872a0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_7f830670 = read_f32(((field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F990u32))) as usize);
    write_f32(this + 0xE0, field_7f830670);
    let result = call3(0x8016_A150, (this + 0x1AC) as u32, (this + 0xDC) as u32, (field_4.rotate_left(2) & 0x3FC).wrapping_add(platform::rel(0x807C_F960u32)));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807872D0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_slot_18_807872d0(this: usize) -> u32 {
    let object_2b4 = read_u32(this + 0x2B4) as usize;
    let field_c = u32::from(read_u8(object_2b4 + 0xC));
    if field_c == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x807C_F9DCusize));
    write_u8(this + 0x515, 1);
    write_f32(this + 0xE0, global);
    let object_260 = read_u32(this + 0x260) as usize;
    let method = read_u32(object_260 + 0x18) as usize;
    let result = call2(method, (this + 0x260) as u32, platform::rel(0x8083_2CD0u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80787310` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80787310(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787320() {
}

/// Calls `0x800F60E0`.
///
/// # Original (untabled)
/// - Address: `0x80787410` (`d_basesNP`), 68 bytes.
pub unsafe fn call_800f60e0_80787410(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80787460` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80787460(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807874C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807874c0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807874D0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807874d0(this: usize) -> u32 {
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
/// - Address: `0x807874F0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807874f0(this: usize) -> u32 {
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
/// - Address: `0x80787510` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80787510(this: usize) -> u32 {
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
/// - Address: `0x80787530` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80787530(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80787540` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80787540(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80787550` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80787550(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80787560` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80787560(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80787570` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80787570(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80787580` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80787580(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80787590` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80787590(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807875A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807875a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80787850` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80787850() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_8E38u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807878D0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807878d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80787960` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80787960() -> u32 {
    let result = call1(0x8016_28C0, 0x440);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_7990usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80787AA0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80787aa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x80787E40` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_438_80787e40(this: usize) {
    write_u32(this + 0x438, 0);
    write_u32(this + 0x43C, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787E50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787e50() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80787E60` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80787e60() -> f32 {
    let global = read_f32(platform::rel(0x807C_FA0Cusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787E70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787e70() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80787E80` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80787e80() -> f32 {
    let global = read_f32(platform::rel(0x807C_FA08usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787e90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80787FC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80787fc0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80787FD0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_800f6920_80787fd0(this: usize) -> u32 {
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x14) as usize;
    call1(method, (this + 0x1A4) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x70) as usize;
    call1(method_2, this as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80788030` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80788030() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80788040` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_80788040(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_198 = read_u32(this + 0x198);
    if field_198 != result {
        let object_1a4 = read_u32(this + 0x1A4) as usize;
        let method = read_u32(object_1a4 + 0x10) as usize;
        call1(method, (this + 0x1A4) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807882D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807882d0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80788300` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_80789c60_80788300(this: usize) -> u32 {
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
    let method_call = platform::guest_fn!(platform::rel(0x8078_9C60usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_102, field_100, field_b0, field_ac);
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_1c, local_20, local_24);
    let local_18 = u32::from(read_u16(stack + 0x10));
    let local_16 = u32::from(read_u16(stack + 0xE));
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 8, local_18 as u16);
    write_u16(stack + 4, local_16 as u16);
    write_u16(stack, local_14 as u16);
    call5(0x8016_EF50, (this + 0x7C) as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32, local_16);
    call2(0x8016_A170, (this + 0x1A4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x1A4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x1A4) as u32, 0);
    let object_420 = read_u32(this + 0x420) as usize;
    let field_c = read_f32(object_420 + 0xC);
    let field_8 = read_f32(object_420 + 8);
    let method_call = platform::guest_fn!(0x800F_6910, fn(u32, u32, f32, f32) -> u32);
    let result_7 = method_call(this as u32, object_420 as u32, field_c, field_8);
    result_7
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80788400` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_801c14c0_80788400(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1A0) as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b4_2 = read_f32(pointer + 0xB4);
    let field_b0 = read_f32(pointer + 0xB0);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac = read_f32(pointer + 0xAC);
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x3D8, fsubs(f64::from(field_b4_2), f64::from(field_b4)));
    write_f32(this + 0x3D4, fsubs(f64::from(field_b0), f64::from(field_b0_2)));
    write_f32(this + 0x3D0, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
    let global = read_f32(0x8037_7DEC);
    write_f32(this + 0x3DC, global);
    let global_2 = read_f32(0x8037_7DF0);
    write_f32(this + 0x3E0, global_2);
    let global_3 = read_f32(0x8037_7DF4);
    write_f32(this + 0x3E4, global_3);
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(field_b0_2)));
    write_f32(stack + 8, fsubs(f64::from(field_b4_2), f64::from(field_b4)));
    let method_call = platform::guest_fn!(0x801C_14C0, fn(u32, u32, u32, u32, f32, f32, f32) -> f32);
    let result = method_call((this + 0x3D0) as u32, 0x8037_7DEC, 0x8037_0000, pointer as u32, fsubs(f64::from(field_ac), f64::from(field_ac_2)), fsubs(f64::from(field_b0), f64::from(field_b0_2)), fsubs(f64::from(field_b4_2), f64::from(field_b4)));
    let global_4 = read_f32(platform::rel(0x807C_FA50usize));
    if result < global_4 {
        let global_5 = read_f32(platform::rel(0x807C_FA0Cusize));
        write_f32(this + 0x3E4, global_5);
    }
    call2(0x800F_6410, this as u32, (this + 0x3DC) as u32);
    let result_3 = call1(platform::rel(0x8078_84D0usize), this as u32);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807884E0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_8078a270_807884e0(this: usize) -> u32 {
    let result = call1(platform::rel(0x8078_A270usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let object_428 = read_u32(this + 0x428) as usize;
        let field_d = u32::from(read_u8(object_428 + 0xD));
        let chosen_2: u32;
        if field_d != 0 {
            let result_2 = call1(platform::rel(0x8078_8530usize), this as u32);
            chosen_2 = result_2;
        } else {
            chosen_2 = object_428 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80788660` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80788cb0_80788660(this: usize) -> u32 {
    let result = call1(platform::rel(0x8078_8CB0usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let field_418 = read_u32(this + 0x418);
        if (field_418 as i32) > 0 {
            write_u32(this + 0x418, field_418.wrapping_sub(1));
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xA0) as usize;
            call1(method, this as u32);
            write_u8(this + 0x41C, 1);
            return 0;
        }
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Returns 15.
///
/// # Original (untabled)
/// - Address: `0x80788AD0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_15_80788ad0() -> u32 {
    0xF
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80789520` (`d_basesNP`), 624 bytes.
pub unsafe fn return_0_80789520() -> u32 {
    0
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80789ED0` (`d_basesNP`), 424 bytes.
pub unsafe fn step_through_8023b300_80789ed0(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8023_B300, arg6);
    let field_4 = read_u32(this + 4);
    let result_2 = call1(platform::rel(0x8078_9D90usize), field_4);
    if result_2 == 0 {
        let field_8 = read_u32(result.wrapping_add(8) as usize);
        let chosen: u32;
        if field_8 != 0 {
            chosen = result.wrapping_add(field_8);
        } else {
            chosen = 0;
        }
        let result_3 = call2(0x802E_1AB4, chosen, platform::rel(0x8081_92DCu32));
        let chosen_2: u32;
        if field_8 != 0 {
            chosen_2 = result.wrapping_add(field_8);
        } else {
            chosen_2 = 0;
        }
        let result_4 = call2(0x802E_1AB4, chosen_2, platform::rel(0x8081_92E4u32));
        if result_4 != 0 {
            if result_3.leading_zeros() >> 5 == 0 {
                let global = u32::from(read_u8(0x8042_A24D));
                let chosen_3: u32;
                if global == 0 {
                    let field_8_2 = read_u32(result.wrapping_add(8) as usize);
                    let chosen_4: u32;
                    if field_8_2 != 0 {
                        chosen_4 = result.wrapping_add(field_8_2);
                    } else {
                        chosen_4 = 0;
                    }
                    let result_5 = call2(0x802E_1AB4, chosen_4, platform::rel(0x8081_92ECu32));
                    let chosen_5: u32;
                    if result_5 == 0 {
                        call2(0x8024_1710, arg5, stack as u32);
                        let local_8 = read_f32(stack);
                        let global_2 = read_f32(platform::rel(0x807C_FAC0usize));
                        write_f32(stack, fsubs(f64::from(local_8), f64::from(global_2)));
                        let method_call = platform::guest_fn!(0x8024_1AA0, fn(u32, u32, f32) -> u32);
                        let result_7 = method_call(arg5, stack as u32, local_8);
                        chosen_5 = result_7;
                    } else {
                        chosen_5 = result_5;
                    }
                    chosen_3 = chosen_5;
                } else {
                    chosen_3 = 0x8043_0000;
                }
                return chosen_3;
            }
        }
        let field_4_2 = read_u32(this + 4);
        call1(platform::rel(0x8078_A170usize), field_4_2);
        let object_4 = read_u32(this + 4) as usize;
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x80) as usize;
        let result_9 = call1(method, object_4 as u32);
        write_u32(stack + 0x1C, (result_9 as i16 as u32) ^ 0x8000_0000);
        write_u32(stack + 0x18, 0x4330_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_FAC8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_FAC8usize) + 4)));
        let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        let global_4 = read_f32(0x8042_DCD8);
        let object_4_2 = read_u32(this + 4) as usize;
        let field_434 = read_f32(object_4_2 + 0x434);
        let method_call = platform::guest_fn!(0x8024_1710, fn(u32, u32, u32, f32, f32) -> u32);
        method_call(arg5, (stack + 0xC) as u32, object_4_2 as u32, fsubs(local_20, global_3), field_434);
        if result_3.leading_zeros() >> 5 != 0 {
            write_f32(stack + 0x10, -(fsubs(f64::from(field_434), f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32))));
        } else {
            write_f32(stack + 0x10, fsubs(f64::from(field_434), f64::from((f64::from(fsubs(local_20, global_3)) * f64::from(global_4)) as f32)));
        }
        call2(0x8024_1AA0, arg5, (stack + 0xC) as u32);
    }
    let global_5 = u32::from(read_u8(0x8042_A24D));
    let chosen_6: u32;
    if global_5 == 0 {
        let field_8_3 = read_u32(result.wrapping_add(8) as usize);
        let chosen_7: u32;
        if field_8_3 != 0 {
            chosen_7 = result.wrapping_add(field_8_3);
        } else {
            chosen_7 = 0;
        }
        let result_12 = call2(0x802E_1AB4, chosen_7, platform::rel(0x8081_92ECu32));
        let chosen_8: u32;
        if result_12 == 0 {
            call2(0x8024_1710, arg5, stack as u32);
            let local_8_2 = read_f32(stack);
            let global_6 = read_f32(platform::rel(0x807C_FAC0usize));
            write_f32(stack, fsubs(f64::from(local_8_2), f64::from(global_6)));
            let method_call = platform::guest_fn!(0x8024_1AA0, fn(u32, u32, f32) -> u32);
            let result_14 = method_call(arg5, stack as u32, local_8_2);
            chosen_8 = result_14;
        } else {
            chosen_8 = result_12;
        }
        chosen_6 = chosen_8;
    } else {
        chosen_6 = 0x8043_0000;
    }
    chosen_6
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8078A080` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8078a080() -> u32 {
    0
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078A140` (`d_basesNP`), 48 bytes.
pub unsafe fn step_through_80789530_8078a140(this: usize) -> u32 {
    let field_370 = read_u32(this + 0x370);
    if field_370 != 0 {
        if field_370 == 1 {
            let result = call1(platform::rel(0x8078_9530usize), this as u32);
            return result;
        }
        if field_370 == 2 {
            let result_2 = call1(platform::rel(0x8078_9790usize), this as u32);
            return result_2;
        }
        return this as u32;
    }
    let result_3 = call1(platform::rel(0x8078_8FD0usize), this as u32);
    result_3
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078A330` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078a330() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_91D8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078A350` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078a350() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_94D4u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078A3D0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078a3d0(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_94A8u32));
    let global = read_u32(platform::rel(0x8081_94C4usize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x80819474`.
///
/// # Original (untabled)
/// - Address: `0x8078A3F0` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819474_8078a3f0() -> u32 {
    platform::rel(0x8081_9474u32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078A400` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078a400(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9448u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078A470` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078a470() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FB38usize));
    let global_3 = read_f32(platform::rel(0x807C_FB3Cusize));
    let global_4 = read_f32(platform::rel(0x807C_FB40usize));
    write_u32(platform::rel(0x8081_942Cusize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9438usize), global_2);
    write_f32(platform::rel(0x8081_943Cusize), global_3);
    write_f32(platform::rel(0x8081_9440usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_A550u32), platform::rel(0x8083_2D20u32), platform::rel(0x8081_9420u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2D30usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2D2Cusize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FB18usize));
        let global_8 = read_f32(platform::rel(0x807C_FB1Cusize));
        let global_9 = read_f32(platform::rel(0x807C_FB20usize));
        let global_10 = read_f32(platform::rel(0x807C_FB24usize));
        let global_11 = read_f32(platform::rel(0x807C_FB28usize));
        let global_12 = read_f32(platform::rel(0x807C_FB2Cusize));
        write_f32(platform::rel(0x8081_9448usize), global_7);
        write_f32(platform::rel(0x8081_944Cusize), global_8);
        write_f32(platform::rel(0x8081_9450usize), global_9);
        write_f32(platform::rel(0x8081_9454usize), global_10);
        write_f32(platform::rel(0x8081_9458usize), global_11);
        write_f32(platform::rel(0x8081_945Cusize), global_12);
        write_u8(platform::rel(0x8083_2D30usize), 1);
        chosen = platform::rel(0x8081_9448u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078A550` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078a550() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9420u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078A570` (`d_basesNP`), 188 bytes.
pub unsafe fn create_8078a570() -> u32 {
    let result = call1(0x8016_28C0, 0x668);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_9750u32));
        call5(0x802D_C9A0, result.wrapping_add(0x44C), platform::rel(0x806F_0060u32), platform::rel(0x8064_B270u32), 0x38, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x4BC), platform::rel(0x806F_0060u32), platform::rel(0x8064_B270u32), 0x38, 3);
        call5(0x802D_C9A0, result.wrapping_add(0x564), platform::rel(0x806F_0060u32), platform::rel(0x8064_B270u32), 0x38, 3);
        write_u32(result.wrapping_add(0x60C) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x610));
    }
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078A630` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_80169d20_8078a630(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_444 = read_u32(this + 0x444) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_9750u32));
        if (object_444 as u32) != 0 {
            if (object_444 as u32) != 0 {
                let vtable = read_u32(object_444) as usize;
                let method_2 = read_u32(vtable + 8) as usize;
                call2(method_2, object_444 as u32, 1);
            }
        }
        let object_664 = read_u32(this + 0x664) as usize;
        if (object_664 as u32) != 0 {
            if (object_664 as u32) != 0 {
                let vtable_2 = read_u32(object_664) as usize;
                let method = read_u32(vtable_2 + 8) as usize;
                call2(method, object_664 as u32, 1);
            }
        }
        call2(0x8016_9D20, (this + 0x610) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0x564) as u32, platform::rel(0x8064_B270u32), 0x38, 3);
        call4(0x802D_CA98, (this + 0x4BC) as u32, platform::rel(0x8064_B270u32), 0x38, 3);
        call4(0x802D_CA98, (this + 0x44C) as u32, platform::rel(0x8064_B270u32), 0x38, 2);
        call2(platform::rel(0x8078_7AE0usize), this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078A770` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078a770(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_9620u32));
    let global = read_u32(platform::rel(0x8081_9668usize));
    write_u32(this + 0x43C, global);
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078A790` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_80162d50_8078a790(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if field_4 & 0xFF == 3 {
        let result = call2(0x8016_2D50, 0x280, 0);
        let field_ac = read_f32(result.wrapping_add(0xAC) as usize);
        write_f32(this + 0xAC, field_ac);
        let field_b0 = read_f32(result.wrapping_add(0xB0) as usize);
        write_f32(this + 0xB0, field_b0);
        let field_b4 = read_f32(result.wrapping_add(0xB4) as usize);
        write_f32(this + 0xB4, field_b4);
        call2(0x800F_6410, this as u32, 0x8037_7DEC);
        let global = read_f32(platform::rel(0x807C_FB60usize));
        let method_call = platform::guest_fn!(platform::rel(0x8078_B1D0usize), fn(u32, u32, f32, f32, f32) -> u32);
        method_call(this as u32, 0, global, global, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x74) as usize;
        call1(method_2, this as u32);
        let field_658 = read_f32(this + 0x658);
        write_f32(this + 0xDC, field_658);
        write_f32(this + 0xE0, field_658);
        write_f32(this + 0xE4, field_658);
        let global_2 = read_f32(0x8037_7DC8);
        write_f32(this + 0xAC, global_2);
        let global_3 = read_f32(0x8037_7DCC);
        write_f32(this + 0xB0, global_3);
        let global_4 = read_f32(0x8037_7DD0);
        write_f32(stack + 0xC, field_658);
        write_f32(stack + 0x10, field_658);
        write_f32(stack + 0x14, field_658);
        write_f32(this + 0xB4, global_4);
        chosen = 0x8037_7DC8;
    } else {
        let chosen_2: u32;
        if field_4 & 0xFF == 4 {
            call2(0x8016_2D50, 0x284, 0);
            let field_658_2 = read_f32(this + 0x658);
            let global_5 = read_f32(0x8037_7DC8);
            write_f32(this + 0xAC, global_5);
            let global_6 = read_f32(platform::rel(0x807C_FB60usize));
            let global_7 = read_f32(0x8037_7DCC);
            write_f32(this + 0xB0, global_7);
            let global_8 = read_f32(platform::rel(0x807C_FB64usize));
            let global_9 = read_f32(0x8037_7DD0);
            write_f32(this + 0xB4, global_9);
            write_f32(stack, field_658_2);
            write_f32(stack + 4, field_658_2);
            write_f32(stack + 8, field_658_2);
            write_f32(this + 0xDC, field_658_2);
            write_f32(this + 0xE0, field_658_2);
            write_f32(this + 0xE4, field_658_2);
            let method_call = platform::guest_fn!(platform::rel(0x8078_B1D0usize), fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call(this as u32, 1, 0x8037_7DC8, global_8, global_6, global_6, field_658_2);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0x74) as usize;
            let result_7 = call1(method, this as u32);
            chosen_2 = result_7;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x8078AB70` (`d_basesNP`), 100 bytes.
pub unsafe fn test_state_8078ab70(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let global = read_u16(platform::rel(0x8081_95E8usize)) as i16 as u32;
    write_u32(stack, 0x4330_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_FB78usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_FB78usize) + 4)));
    write_u32(stack + 4, global ^ 0x8000_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    if field_4 & 0xFF != 3 {
        if field_4 & 0xFF != 4 {
            write_u32(stack + 4, fctiwz(fsubs(local_8, global_2)));
            let local_c = read_u32(stack + 4);
            return local_c;
        }
    }
    let global_3 = read_f32(platform::rel(0x807C_FB60usize));
    write_u32(stack + 4, fctiwz(global_3));
    let local_c_2 = read_u32(stack + 4);
    local_c_2
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078ABE0` (`d_basesNP`), 404 bytes.
pub unsafe fn step_through_80789c60_8078abe0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let object_610 = read_u32(this + 0x610) as usize;
    let method_2 = read_u32(object_610 + 0x1C) as usize;
    call1(method_2, (this + 0x610) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let object_664 = read_u32(this + 0x664) as usize;
    let method = read_u32(object_60 + 0x80) as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let global = read_f32(0x8037_7DD0);
    let global_2 = read_f32(0x8037_7DC8);
    let field_c = read_f32(object_664 + 0xC);
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x14, global_2);
    write_f32(stack + 0x1C, global);
    write_f32(stack + 0x18, field_c);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, object_664 as u32, 0x8037_7DC8, 0x8037_0000, field_102, field_100, field_b0, field_ac, global, global_2, field_c);
    let local_16 = read_u16(stack + 0xE) as i16 as u32;
    write_u16(stack + 0xE, local_16.wrapping_add(result_2) as u16);
    call1(platform::rel(0x8078_9C60usize), this as u32);
    call1(0x8016_8080, (this + 0x1E4) as u32);
    call1(0x8016_8FE0, (this + 0x44C) as u32);
    call1(0x802B_E540, (this + 0x7C) as u32);
    let local_28 = read_f32(stack + 0x20);
    let local_2c = read_f32(stack + 0x24);
    let local_30 = read_f32(stack + 0x28);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, local_1c, local_20, local_24);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x30) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    let local_16_2 = u32::from(read_u16(stack + 0xE));
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 8, local_18 as u16);
    write_u16(stack + 4, local_16_2 as u16);
    write_u16(stack, local_14 as u16);
    call5(0x8016_EF50, (this + 0x7C) as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32, local_16_2);
    call2(0x8016_A170, (this + 0x1A4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x1A4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x1A4) as u32, 0);
    call2(0x8016_A170, (this + 0x610) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x610) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x610) as u32, 0);
    let global_3 = read_f32(platform::rel(0x8081_95C8usize));
    let global_4 = read_f32(platform::rel(0x8081_95C4usize));
    let method_call = platform::guest_fn!(0x800F_6910, fn(u32, u32, f32, f32) -> u32);
    let result_17 = method_call(this as u32, platform::rel(0x8081_95BCu32), global_3, global_4);
    result_17
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078AD80` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_802b9210_8078ad80(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x802B_9210, 0x60);
    let chosen: u32;
    if result != 0 {
        let result_2 = call2(platform::rel(0x80C5_0AA0usize), result, this as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x444, chosen);
    let global = read_f32(platform::rel(0x8081_95C0usize));
    write_f32(this + 0x658, global);
    if field_4 & 0xFF == 4 {
        let global_2 = read_f32(0x8037_7DC8);
        let global_3 = read_f32(0x8037_7DD0);
        let global_4 = read_f32(0x8037_7DCC);
        write_f32(stack, global_2);
        write_f32(stack + 4, global_4);
        write_f32(stack + 8, global_3);
        let method_call = platform::guest_fn!(0x800F_2A00, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result_3 = method_call(0x2A4, this as u32, 0, stack as u32, 0, global_4, global_2);
        write_u32(this + 0x448, result_3);
    } else {
        write_u32(this + 0x448, 0);
    }
    let result_4 = call1(0x802B_9210, 0x40);
    if result_4 != 0 {
        write_u32(result_4 as usize, platform::rel(0x8081_4A34u32));
        let global_5 = read_f32(platform::rel(0x807C_FB60usize));
        write_f32(result_4.wrapping_add(0xC) as usize, global_5);
        write_u32(result_4.wrapping_add(0x20) as usize, 0);
        write_u8(result_4.wrapping_add(0x28) as usize, 0);
    }
    write_u32(this + 0x664, result_4);
    write_u32(result_4.wrapping_add(0x3C) as usize, platform::rel(0x8081_95F0u32));
    write_u8(this + 0x65C, 0);
    result_4
}

/// Calls `0x80C50BE0`.
///
/// # Original (untabled)
/// - Address: `0x8078AE80` (`d_basesNP`), 8 bytes.
pub unsafe fn call_80c50be0_8078ae80(this: usize) -> u32 {
    let field_444 = read_u32(this + 0x444);
    let result = call1(platform::rel(0x80C5_0BE0usize), field_444);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078AE90` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80c50c30_8078ae90(this: usize) -> u32 {
    let field_444 = read_u32(this + 0x444);
    let result = call1(platform::rel(0x80C5_0C30usize), field_444);
    let chosen: u32;
    if result != 0 {
        let field_660 = read_u32(this + 0x660);
        let global = read_u32(0x8042_A26C);
        call2(0x8010_34E0, global, field_660);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x68) as usize;
        let result_3 = call1(method, this as u32);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x801038F0`.
///
/// # Original (untabled)
/// - Address: `0x8078AEF0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_801038f0_8078aef0(this: usize) -> u32 {
    let field_664 = read_u32(this + 0x664);
    let global = read_f32(platform::rel(0x807C_FB60usize));
    let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, f32) -> u32);
    let result = method_call(field_664, 1, 0xFFFF_FFFF, global);
    result
}

/// Calls `0x801037C0`.
///
/// # Original (untabled)
/// - Address: `0x8078AF10` (`d_basesNP`), 8 bytes.
pub unsafe fn call_801037c0_8078af10(this: usize) -> u32 {
    let field_664 = read_u32(this + 0x664);
    let result = call1(0x8010_37C0, field_664);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8078AF20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8078af20(this: usize) -> u32 {
    let object_610 = read_u32(this + 0x610) as usize;
    let method = read_u32(object_610 + 0x14) as usize;
    call1(method, (this + 0x610) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078B330` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_801680c0_8078b330(arg3: u32, arg4: u32) -> u32 {
    let method_call = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32);
    let result = method_call(arg3.wrapping_add(arg4.wrapping_mul(0x38)).wrapping_add(0x4BC));
    let global = read_f32(platform::rel(0x807C_FB60usize));
    let chosen: u32;
    if !(global == result) {
        let field_4e4 = read_f32(arg3.wrapping_add(arg4.wrapping_mul(0x38)).wrapping_add(0x4E4) as usize);
        let method_call = platform::guest_fn!(0x8016_8080, fn(u32, u32) -> f32);
        let result_2 = method_call(arg3.wrapping_add(arg4.wrapping_mul(0x38)).wrapping_add(0x4BC), arg3.wrapping_add(arg4.wrapping_mul(0x38)));
        let global_2 = read_f32(platform::rel(0x807C_FB70usize));
        let chosen_2: u32;
        if !(result_2 == fsubs(f64::from(field_4e4), f64::from(global_2))) {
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

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078B420` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8078b420() -> f32 {
    let global = read_f32(platform::rel(0x807C_FB80usize));
    global
}

/// Returns 17.
///
/// # Original (untabled)
/// - Address: `0x8078B430` (`d_basesNP`), 8 bytes.
pub unsafe fn return_17_8078b430() -> u32 {
    0x11
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078B440` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8078b440() -> f32 {
    let global = read_f32(platform::rel(0x8081_95ECusize));
    global
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078B450` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078b450(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_95BCu32));
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078B540` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078b540() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9598u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078B560` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078b560() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_98E4u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078B5E0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078b5e0(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_98B8u32));
    let global = read_u32(platform::rel(0x8081_98D4usize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x80819884`.
///
/// # Original (untabled)
/// - Address: `0x8078B600` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819884_8078b600() -> u32 {
    platform::rel(0x8081_9884u32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078B610` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078b610(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9858u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078B680` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078b680() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FBB0usize));
    let global_3 = read_f32(platform::rel(0x807C_FBB4usize));
    let global_4 = read_f32(platform::rel(0x807C_FBB8usize));
    write_u32(platform::rel(0x8081_983Cusize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9848usize), global_2);
    write_f32(platform::rel(0x8081_984Cusize), global_3);
    write_f32(platform::rel(0x8081_9850usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_B760u32), platform::rel(0x8083_2D50u32), platform::rel(0x8081_9830u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2D60usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2D5Cusize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FB90usize));
        let global_8 = read_f32(platform::rel(0x807C_FB94usize));
        let global_9 = read_f32(platform::rel(0x807C_FB98usize));
        let global_10 = read_f32(platform::rel(0x807C_FB9Cusize));
        let global_11 = read_f32(platform::rel(0x807C_FBA0usize));
        let global_12 = read_f32(platform::rel(0x807C_FBA4usize));
        write_f32(platform::rel(0x8081_9858usize), global_7);
        write_f32(platform::rel(0x8081_985Cusize), global_8);
        write_f32(platform::rel(0x8081_9860usize), global_9);
        write_f32(platform::rel(0x8081_9864usize), global_10);
        write_f32(platform::rel(0x8081_9868usize), global_11);
        write_f32(platform::rel(0x8081_986Cusize), global_12);
        write_u8(platform::rel(0x8083_2D60usize), 1);
        chosen = platform::rel(0x8081_9858u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078B760` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078b760() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9830u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078B780` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078b780() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_9A64u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078B800` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078b800(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_9A38u32));
    let global = read_u32(platform::rel(0x8081_9A54usize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x808199FC`.
///
/// # Original (untabled)
/// - Address: `0x8078B820` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_808199fc_8078b820() -> u32 {
    platform::rel(0x8081_99FCu32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078B830` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078b830(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_99D0u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078B8A0` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078b8a0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FBE0usize));
    let global_3 = read_f32(platform::rel(0x807C_FBE4usize));
    let global_4 = read_f32(platform::rel(0x807C_FBE8usize));
    write_u32(platform::rel(0x8081_99B4usize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_99C0usize), global_2);
    write_f32(platform::rel(0x8081_99C4usize), global_3);
    write_f32(platform::rel(0x8081_99C8usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_B980u32), platform::rel(0x8083_2D68u32), platform::rel(0x8081_99A8u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2D78usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2D74usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FBC0usize));
        let global_8 = read_f32(platform::rel(0x807C_FBC4usize));
        let global_9 = read_f32(platform::rel(0x807C_FBC8usize));
        let global_10 = read_f32(platform::rel(0x807C_FBCCusize));
        let global_11 = read_f32(platform::rel(0x807C_FBD0usize));
        let global_12 = read_f32(platform::rel(0x807C_FBD4usize));
        write_f32(platform::rel(0x8081_99D0usize), global_7);
        write_f32(platform::rel(0x8081_99D4usize), global_8);
        write_f32(platform::rel(0x8081_99D8usize), global_9);
        write_f32(platform::rel(0x8081_99DCusize), global_10);
        write_f32(platform::rel(0x8081_99E0usize), global_11);
        write_f32(platform::rel(0x8081_99E4usize), global_12);
        write_u8(platform::rel(0x8083_2D78usize), 1);
        chosen = platform::rel(0x8081_99D0u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078B980` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078b980() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_99A8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078B9A0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078b9a0() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_9BE4u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078BA20` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078ba20(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_9BB8u32));
    let global = read_u32(platform::rel(0x8081_9BD4usize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x80819B7C`.
///
/// # Original (untabled)
/// - Address: `0x8078BA40` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819b7c_8078ba40() -> u32 {
    platform::rel(0x8081_9B7Cu32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078BA50` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078ba50(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9B50u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078BAC0` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078bac0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FC10usize));
    let global_3 = read_f32(platform::rel(0x807C_FC14usize));
    let global_4 = read_f32(platform::rel(0x807C_FC18usize));
    write_u32(platform::rel(0x8081_9B34usize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9B40usize), global_2);
    write_f32(platform::rel(0x8081_9B44usize), global_3);
    write_f32(platform::rel(0x8081_9B48usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_BBA0u32), platform::rel(0x8083_2D80u32), platform::rel(0x8081_9B28u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2D90usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2D8Cusize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FBF0usize));
        let global_8 = read_f32(platform::rel(0x807C_FBF4usize));
        let global_9 = read_f32(platform::rel(0x807C_FBF8usize));
        let global_10 = read_f32(platform::rel(0x807C_FBFCusize));
        let global_11 = read_f32(platform::rel(0x807C_FC00usize));
        let global_12 = read_f32(platform::rel(0x807C_FC04usize));
        write_f32(platform::rel(0x8081_9B50usize), global_7);
        write_f32(platform::rel(0x8081_9B54usize), global_8);
        write_f32(platform::rel(0x8081_9B58usize), global_9);
        write_f32(platform::rel(0x8081_9B5Cusize), global_10);
        write_f32(platform::rel(0x8081_9B60usize), global_11);
        write_f32(platform::rel(0x8081_9B64usize), global_12);
        write_u8(platform::rel(0x8083_2D90usize), 1);
        chosen = platform::rel(0x8081_9B50u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078BBA0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078bba0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9B28u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078BBC0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078bbc0() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_9D5Cu32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078BC40` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078bc40(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_9D30u32));
    let global = read_u32(platform::rel(0x8081_9D4Cusize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x80819CFC`.
///
/// # Original (untabled)
/// - Address: `0x8078BC60` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819cfc_8078bc60() -> u32 {
    platform::rel(0x8081_9CFCu32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078BC70` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078bc70(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9CD0u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078BCE0` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078bce0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FC40usize));
    let global_3 = read_f32(platform::rel(0x807C_FC44usize));
    let global_4 = read_f32(platform::rel(0x807C_FC48usize));
    write_u32(platform::rel(0x8081_9CB4usize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9CC0usize), global_2);
    write_f32(platform::rel(0x8081_9CC4usize), global_3);
    write_f32(platform::rel(0x8081_9CC8usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_BDC0u32), platform::rel(0x8083_2D98u32), platform::rel(0x8081_9CA8u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2DA8usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2DA4usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FC20usize));
        let global_8 = read_f32(platform::rel(0x807C_FC24usize));
        let global_9 = read_f32(platform::rel(0x807C_FC28usize));
        let global_10 = read_f32(platform::rel(0x807C_FC2Cusize));
        let global_11 = read_f32(platform::rel(0x807C_FC30usize));
        let global_12 = read_f32(platform::rel(0x807C_FC34usize));
        write_f32(platform::rel(0x8081_9CD0usize), global_7);
        write_f32(platform::rel(0x8081_9CD4usize), global_8);
        write_f32(platform::rel(0x8081_9CD8usize), global_9);
        write_f32(platform::rel(0x8081_9CDCusize), global_10);
        write_f32(platform::rel(0x8081_9CE0usize), global_11);
        write_f32(platform::rel(0x8081_9CE4usize), global_12);
        write_u8(platform::rel(0x8083_2DA8usize), 1);
        chosen = platform::rel(0x8081_9CD0u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078BDC0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078bdc0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9CA8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078BDE0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078bde0() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_9ED0u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078BE60` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078be60(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_9EA8u32));
    let global = read_u32(platform::rel(0x8081_9EC0usize));
    write_u32(this + 0x43C, global);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078BE80` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8078be80() -> u32 {
    let global = read_u16(platform::rel(0x8081_9E7Cusize)) as i16 as u32;
    global
}

/// Returns the address `0x80819E70`.
///
/// # Original (untabled)
/// - Address: `0x8078BE90` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819e70_8078be90() -> u32 {
    platform::rel(0x8081_9E70u32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078BEA0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078bea0(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9E44u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078BF10` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078bf10() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FC70usize));
    let global_3 = read_f32(platform::rel(0x807C_FC74usize));
    let global_4 = read_f32(platform::rel(0x807C_FC78usize));
    write_u32(platform::rel(0x8081_9E2Cusize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9E38usize), global_2);
    write_f32(platform::rel(0x8081_9E3Cusize), global_3);
    write_f32(platform::rel(0x8081_9E40usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_BFF0u32), platform::rel(0x8083_2DB0u32), platform::rel(0x8081_9E20u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2DC0usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2DBCusize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FC50usize));
        let global_8 = read_f32(platform::rel(0x807C_FC54usize));
        let global_9 = read_f32(platform::rel(0x807C_FC58usize));
        let global_10 = read_f32(platform::rel(0x807C_FC5Cusize));
        let global_11 = read_f32(platform::rel(0x807C_FC60usize));
        let global_12 = read_f32(platform::rel(0x807C_FC64usize));
        write_f32(platform::rel(0x8081_9E44usize), global_7);
        write_f32(platform::rel(0x8081_9E48usize), global_8);
        write_f32(platform::rel(0x8081_9E4Cusize), global_9);
        write_f32(platform::rel(0x8081_9E50usize), global_10);
        write_f32(platform::rel(0x8081_9E54usize), global_11);
        write_f32(platform::rel(0x8081_9E58usize), global_12);
        write_u8(platform::rel(0x8083_2DC0usize), 1);
        chosen = platform::rel(0x8081_9E44u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078BFF0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078bff0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9E20u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078C010` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8078c010() -> u32 {
    let result = call1(0x8016_28C0, 0x444);
    if result != 0 {
        call1(platform::rel(0x8078_7990usize), result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_A04Cu32));
    }
    result
}

/// Stores 2 fields, starting at `+0x438`.
///
/// # Original (untabled)
/// - Address: `0x8078C090` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_438_8078c090(this: usize) {
    write_u32(this + 0x438, platform::rel(0x8081_A020u32));
    let global = read_u32(platform::rel(0x8081_A03Cusize));
    write_u32(this + 0x43C, global);
}

/// Returns the address `0x80819FEC`.
///
/// # Original (untabled)
/// - Address: `0x8078C0B0` (`d_basesNP`), 16 bytes.
pub unsafe fn address_of_80819fec_8078c0b0() -> u32 {
    platform::rel(0x8081_9FECu32)
}

/// Writes fixed values, starting at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x8078C0C0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_420_8078c0c0(this: usize) {
    write_u32(this + 0x420, platform::rel(0x8081_9FC0u32));
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078C130` (`d_basesNP`), 224 bytes.
pub unsafe fn call_80600160_8078c130() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FCA0usize));
    let global_3 = read_f32(platform::rel(0x807C_FCA4usize));
    let global_4 = read_f32(platform::rel(0x807C_FCA8usize));
    write_u32(platform::rel(0x8081_9FA4usize), global);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(platform::rel(0x8081_9FB0usize), global_2);
    write_f32(platform::rel(0x8081_9FB4usize), global_3);
    write_f32(platform::rel(0x8081_9FB8usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_C210u32), platform::rel(0x8083_2DC8u32), platform::rel(0x8081_9F98u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2DD8usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2DD4usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FC80usize));
        let global_8 = read_f32(platform::rel(0x807C_FC84usize));
        let global_9 = read_f32(platform::rel(0x807C_FC88usize));
        let global_10 = read_f32(platform::rel(0x807C_FC8Cusize));
        let global_11 = read_f32(platform::rel(0x807C_FC90usize));
        let global_12 = read_f32(platform::rel(0x807C_FC94usize));
        write_f32(platform::rel(0x8081_9FC0usize), global_7);
        write_f32(platform::rel(0x8081_9FC4usize), global_8);
        write_f32(platform::rel(0x8081_9FC8usize), global_9);
        write_f32(platform::rel(0x8081_9FCCusize), global_10);
        write_f32(platform::rel(0x8081_9FD0usize), global_11);
        write_f32(platform::rel(0x8081_9FD4usize), global_12);
        write_u8(platform::rel(0x8083_2DD8usize), 1);
        chosen = platform::rel(0x8081_9FC0u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078C210` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078c210() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_9F98u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078C230` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8078c230() -> u32 {
    let result = call1(0x8016_28C0, 0x7B4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_C260usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078C320` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_802dca98_8078c320(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x770), platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_6A70, arg3.wrapping_add(0x744), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x704), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x6E8), 0xFFFF_FFFF);
        call2(0x800F_74A0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078C3C0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8078c500_8078c3c0(this: usize) -> u32 {
    call1(platform::rel(0x8078_C500usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807C_FD2Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    write_u32(this + 0x6C0, platform::rel(0x807C_FCC0u32));
    let method_call = platform::guest_fn!(platform::rel(0x8078_C6D0usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x807C_FCC0u32), field_b4, field_b0, field_ac);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xC8) as usize;
    call1(method, this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078C440` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800f6920_8078c440(this: usize) -> u32 {
    let object_704 = read_u32(this + 0x704) as usize;
    let method = read_u32(object_704 + 0x14) as usize;
    call1(method, (this + 0x704) as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078C490` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_8078c490(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_6fc = read_u32(this + 0x6FC);
    if field_6fc != result {
        let object_770 = read_u32(this + 0x770) as usize;
        let method_2 = read_u32(object_770 + 0x10) as usize;
        call1(method_2, (this + 0x770) as u32);
        let object_704 = read_u32(this + 0x704) as usize;
        let method = read_u32(object_704 + 0x10) as usize;
        call1(method, (this + 0x704) as u32);
    }
    1
}

/// Calls `0x800F8820`.
///
/// # Original (untabled)
/// - Address: `0x8078C6B0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800f8820_8078c6b0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x807C_FD38usize));
    let global_2 = read_f32(platform::rel(0x807C_FCCCusize));
    let global_3 = read_f32(platform::rel(0x807C_FCC8usize));
    let method_call = platform::guest_fn!(0x800F_8820, fn(u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(arg3, arg3.wrapping_add(0x704), platform::rel(0x807C_FCC0u32), global, global_2, global_3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078C730` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_800f7ca0_8078c730(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_FCC0usize));
    let method_call = platform::guest_fn!(0x800F_7CA0, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    let field_6e0 = read_u32(this + 0x6E0);
    let chosen: u32;
    if (field_6e0 as i32) < 0 {
        let global_2 = read_u32(0x8042_A26C);
        let result_2 = call5(0x8010_3420, global_2, 8, (this + 0xAC) as u32, 0, 0);
        write_u32(this + 0x6E0, result_2);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800F8230`.
///
/// # Original (untabled)
/// - Address: `0x8078C7F0` (`d_basesNP`), 80 bytes.
pub unsafe fn call_800f8230_8078c7f0(this: usize, arg4: u32) -> u32 {
    let result = call1(0x800F_8230, this as u32);
    if result == 0 {
        if arg4 != 0xFFFF_FFFF {
            write_u8(this + 0x139, 1);
        }
    }
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078C980` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8078c980() -> f32 {
    let global = read_f32(platform::rel(0x807C_FCD0usize));
    global
}

/// Calls `0x800F8680`.
///
/// # Original (untabled)
/// - Address: `0x8078CA10` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800f8680_8078ca10(arg3: u32) -> u32 {
    let result = call2(0x800F_8680, arg3, 0x7D0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078CA20` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_800f84c0_8078ca20(this: usize) -> u32 {
    call1(0x800F_84C0, this as u32);
    write_u32(this + 0x6C8, 1);
    write_u32(this + 0x6CC, 1);
    write_u8(this + 0x7B0, 1);
    let result_2 = call1(0x800F_8AD0, this as u32);
    result_2
}

/// Calls `0x800F8AD0`.
///
/// # Original (untabled)
/// - Address: `0x8078CCF0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800f8ad0_8078ccf0(this: usize) -> u32 {
    let field_6d4 = read_u32(this + 0x6D4);
    write_u32(this + 0x6BC, 0xA);
    write_u16(this + 0x7A8, 0x320);
    write_u32(this + 0x7AC, field_6d4 << 1);
    let result = call3(0x800F_8AD0, this as u32, 0x320, 0xA);
    result
}

/// Returns -8000.
///
/// # Original (untabled)
/// - Address: `0x8078CD90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_minus_8000_8078cd90() -> u32 {
    0xFFFF_E0C0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078CDA0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8078cda0() -> f32 {
    let global = read_f32(platform::rel(0x807C_FD14usize));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x8078CDB0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801680e0_8078cdb0(arg3: u32) -> u32 {
    let result = call1(0x8016_80E0, arg3.wrapping_add(0x770));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8078CDC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8078cdc0() {
}

/// Returns 50.
///
/// # Original (untabled)
/// - Address: `0x8078CF50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_50_8078cf50() -> u32 {
    0x32
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8078D190` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8078d190() -> u32 {
    0
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8078D1A0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_0_8078d1a0() -> u32 {
    write_u8(platform::rel(0x8083_2DF0usize), 0);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078D240` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078d240() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_A110u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078D260` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8078d260() -> u32 {
    let result = call1(0x8016_28C0, 0x1F8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_D290usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078D310` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80168d80_8078d310(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_1f4 = read_u32(this + 0x1F4) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_A418u32));
        if (object_1f4 as u32) != 0 {
            if (object_1f4 as u32) != 0 {
                let vtable = read_u32(object_1f4) as usize;
                let method = read_u32(vtable + 8) as usize;
                call2(method, object_1f4 as u32, 1);
            }
        }
        if ((this + 0x1B8) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x1B8) as u32, 0);
        }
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078D3F0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_802b9210_8078d3f0(this: usize) -> u32 {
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
    write_u32(this + 0x1F4, result);
    let global = read_u16(platform::rel(0x807C_FD50usize)) as i16 as u32;
    write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x807C_FD50u32));
    let global_2 = read_u16(platform::rel(0x807C_FD52usize)) as i16 as u32;
    write_u32(result.wrapping_add(4) as usize, global.wrapping_sub(1));
    write_u32(result.wrapping_add(8) as usize, global_2);
    call3(platform::rel(0x8078_D560usize), this as u32, global.wrapping_sub(1), platform::rel(0x807C_FD50u32));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x807C_FD54usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8078_D710usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_b4, field_b0, field_ac);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078D4B0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_8078d7c0_8078d4b0(this: usize) -> u32 {
    let object_1f4 = read_u32(this + 0x1F4) as usize;
    let vtable = read_u32(object_1f4) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    call1(method_2, object_1f4 as u32);
    write_u8(this + 0x139, 1);
    call1(platform::rel(0x8078_D7C0usize), this as u32);
    call1(platform::rel(0x8078_D710usize), this as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x1C) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8078D520` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8078d520(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8078D550` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8078d550() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078D810` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8078d810() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FD60usize));
    let global_2 = read_f32(platform::rel(0x807C_FD64usize));
    let global_3 = read_f32(platform::rel(0x807C_FD68usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_A3CCusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_A3D8usize), global);
    write_f32(platform::rel(0x8081_A3DCusize), global_2);
    write_f32(platform::rel(0x8081_A3E0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_D8A0u32), platform::rel(0x8083_2DF8u32), platform::rel(0x8081_A3C0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E04usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078D8A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078d8a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_A3C0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078D8C0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8078d8c0() -> u32 {
    let result = call1(0x8016_28C0, 0x1D4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_D8F0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078D940` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_80014a20_8078d940(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        write_u32(this + 0x60, platform::rel(0x8081_A838u32));
        let field_1c0 = read_u32(this + 0x1C0);
        call2(0x8001_4A20, field_1c0, platform::rel(0x8081_A838u32));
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

/// Calls `0x8078DB80`.
///
/// # Original (untabled)
/// - Address: `0x8078D9E0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_8078db80_8078d9e0(this: usize) -> u32 {
    call1(platform::rel(0x8078_DB80usize), this as u32);
    write_u8(this + 0x1A8, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078DA20` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_801015e0_8078da20(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method = read_u32(object_60 + 0x60) as usize;
    call3(method, this as u32, result, field_164);
    let field_1ac = read_u32(this + 0x1AC);
    if (field_1ac as i32) > 0 {
        write_u32(this + 0x1AC, field_1ac.wrapping_sub(1));
    } else {
        if field_1ac == 0 {
            let field_1a8 = u32::from(read_u8(this + 0x1A8));
            if field_1a8 == 1 {
                let pointer_2 = read_u32(0x8042_9F7C) as usize;
                write_u8(pointer_2 + 0x394, 1);
                write_u8(this + 0x1A8, 0);
            }
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8078DB70` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8078db70() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8078F420` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8078f420() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FD7Cusize));
    let global_2 = read_f32(platform::rel(0x807C_FD80usize));
    let global_3 = read_f32(platform::rel(0x807C_FD84usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_A53Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_A548usize), global);
    write_f32(platform::rel(0x8081_A54Cusize), global_2);
    write_f32(platform::rel(0x8081_A550usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8078_F4B0u32), platform::rel(0x8083_2E08u32), platform::rel(0x8081_A530u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E14usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8078F4B0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8078f4b0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_A530u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8078F4D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8078f4d0() -> u32 {
    let result = call1(0x8016_28C0, 0x2C4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8078_F500usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078F5B0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_801676a0_8078f5b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x1E8), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x1B0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x1B0), 0);
        }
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

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078F670` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_8078fc80_8078f670(this: usize) -> u32 {
    write_u32(this + 0x21C, 0xFFFF_FFFF);
    write_u32(this + 0x220, 0xFFFF_FFFF);
    write_u32(this + 0x224, 0xFFFF_FFFF);
    write_u32(this + 0x228, 0xFFFF_FFFF);
    write_u32(this + 0x22C, 0xFFFF_FFFF);
    write_u32(this + 0x230, 0xFFFF_FFFF);
    write_u32(this + 0x234, 0xFFFF_FFFF);
    write_u32(this + 0x238, 0xFFFF_FFFF);
    write_u32(this + 0x23C, 0xFFFF_FFFF);
    write_u32(this + 0x240, 0xFFFF_FFFF);
    write_u32(this + 0x244, 0xFFFF_FFFF);
    write_u32(this + 0x248, 0xFFFF_FFFF);
    write_u32(this + 0x24C, 0xFFFF_FFFF);
    write_u32(this + 0x250, 0xFFFF_FFFF);
    write_u32(this + 0x254, 0xFFFF_FFFF);
    write_u32(this + 0x258, 0xFFFF_FFFF);
    write_u32(this + 0x25C, 0xFFFF_FFFF);
    call1(platform::rel(0x8078_FC80usize), this as u32);
    call1(platform::rel(0x8078_FF30usize), this as u32);
    call1(platform::rel(0x8078_F880usize), this as u32);
    call1(platform::rel(0x8079_01E0usize), this as u32);
    call3(0x8016_A2A0, (this + 0x1A4) as u32, 0xFFFF_FFFF, 0x81);
    call1(platform::rel(0x8078_FAD0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_FD8Cusize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8078F740` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_801015e0_8078f740(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    call1(platform::rel(0x8078_FAD0usize), this as u32);
    let object_1ec = read_u32(this + 0x1EC) as usize;
    let chosen: u32;
    if (object_1ec as u32) != 0 {
        write_u32(stack, 0x802F_8658);
        let vtable = read_u32(object_1ec) as usize;
        let method_4 = read_u32(vtable + 8) as usize;
        let result_4 = call2(method_4, object_1ec as u32, stack as u32);
        let chosen_2: u32;
        if result_4 != 0 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    let chosen_3: u32;
    if chosen != 0 {
        chosen_3 = object_1ec as u32;
    } else {
        chosen_3 = 0;
    }
    if chosen_3 != 0 {
        let object_1e8 = read_u32(this + 0x1E8) as usize;
        let method_3 = read_u32(object_1e8 + 0x14) as usize;
        call1(method_3, (this + 0x1E8) as u32);
    }
    call1(platform::rel(0x8079_0280usize), this as u32);
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x1C) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8078F840` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8078f840(this: usize) -> u32 {
    let object_1a4 = read_u32(this + 0x1A4) as usize;
    let method = read_u32(object_1a4 + 0x14) as usize;
    call1(method, (this + 0x1A4) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8078F870` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8078f870() -> u32 {
    1
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80790390` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80790390() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FD98usize));
    let global_2 = read_f32(platform::rel(0x807C_FD9Cusize));
    let global_3 = read_f32(platform::rel(0x807C_FDA0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_A8C4usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_A8D0usize), global);
    write_f32(platform::rel(0x8081_A8D4usize), global_2);
    write_f32(platform::rel(0x8081_A8D8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_0420u32), platform::rel(0x8083_2E18u32), platform::rel(0x8081_A8B8u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E24usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80790420` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80790420() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_A8B8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80790440` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80790440() -> u32 {
    let result = call1(0x8016_28C0, 0x804);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_0470usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80790530` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_802dca98_80790530(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let object_7f4 = read_u32(this + 0x7F4) as usize;
        write_u32(this + 0x60, platform::rel(0x8081_ADB0u32));
        if (object_7f4 as u32) != 0 {
            if (object_7f4 as u32) != 0 {
                let vtable = read_u32(object_7f4) as usize;
                let method_2 = read_u32(vtable + 8) as usize;
                call2(method_2, object_7f4 as u32, 1);
            }
        }
        let object_7f8 = read_u32(this + 0x7F8) as usize;
        if (object_7f8 as u32) != 0 {
            if (object_7f8 as u32) != 0 {
                let vtable_2 = read_u32(object_7f8) as usize;
                let method = read_u32(vtable_2 + 8) as usize;
                call2(method, object_7f8 as u32, 1);
            }
        }
        call4(0x802D_CA98, (this + 0x7BC) as u32, platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_9D20, (this + 0x77C) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x73C) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0x704) as u32, platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8006_9060, (this + 0x6E8) as u32, 0xFFFF_FFFF);
        call2(0x800F_74A0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80790640` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_80790840_80790640(this: usize) -> u32 {
    call1(platform::rel(0x8079_0840usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_FE3Cusize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    write_u32(this + 0x6C0, platform::rel(0x807C_FDC0u32));
    let method_call = platform::guest_fn!(0x802B_9210, fn(u32, f32, f32, f32) -> u32);
    let result_2 = method_call(0x40, field_b4, field_b0, field_ac);
    if result_2 != 0 {
        let global_2 = read_f32(platform::rel(0x807C_FE38usize));
        write_u32(result_2 as usize, platform::rel(0x8081_4A34u32));
        write_f32(result_2.wrapping_add(0xC) as usize, global_2);
        write_u32(result_2.wrapping_add(0x20) as usize, 0);
        write_u8(result_2.wrapping_add(0x28) as usize, 0);
    }
    write_u32(this + 0x7F4, result_2);
    write_u32(result_2.wrapping_add(0x3C) as usize, platform::rel(0x807C_FE28u32));
    let result_3 = call2(0x802B_9210, 0x40, platform::rel(0x807C_FDC0u32));
    if result_3 != 0 {
        let global_3 = read_f32(platform::rel(0x807C_FE38usize));
        write_u32(result_3 as usize, platform::rel(0x8081_4A34u32));
        write_f32(result_3.wrapping_add(0xC) as usize, global_3);
        write_u32(result_3.wrapping_add(0x20) as usize, 0);
        write_u8(result_3.wrapping_add(0x28) as usize, 0);
    }
    write_u32(this + 0x7F8, result_3);
    write_u32(result_3.wrapping_add(0x3C) as usize, platform::rel(0x807C_FE28u32));
    call2(platform::rel(0x8079_0BE0usize), this as u32, platform::rel(0x807C_FDC0u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xC8) as usize;
    call1(method, this as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80790750` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_800f6920_80790750(this: usize) -> u32 {
    let object_73c = read_u32(this + 0x73C) as usize;
    let method = read_u32(object_73c + 0x14) as usize;
    call1(method, (this + 0x73C) as u32);
    let object_77c = read_u32(this + 0x77C) as usize;
    let method_2 = read_u32(object_77c + 0x14) as usize;
    call1(method_2, (this + 0x77C) as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80790A00` (`d_basesNP`), 472 bytes.
pub unsafe fn step_through_801015e0_80790a00(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A1AC);
    let result = call1(0x8010_15E0, global);
    if result.leading_zeros() >> 5 != 1 {
        let field_6c4 = read_u32(this + 0x6C4);
        if field_6c4 != 2 {
            let field_7f4 = read_u32(this + 0x7F4);
            call1(0x8010_37C0, field_7f4);
            let field_7f8 = read_u32(this + 0x7F8);
            call1(0x8010_37C0, field_7f8);
        }
    }
    let object_73c = read_u32(this + 0x73C) as usize;
    let method = read_u32(object_73c + 0x1C) as usize;
    call1(method, (this + 0x73C) as u32);
    let object_77c = read_u32(this + 0x77C) as usize;
    let method_2 = read_u32(object_77c + 0x1C) as usize;
    call1(method_2, (this + 0x77C) as u32);
    let object_7f4 = read_u32(this + 0x7F4) as usize;
    let object_7f8 = read_u32(this + 0x7F8) as usize;
    let field_c = read_f32(object_7f4 + 0xC);
    let field_c_2 = read_f32(object_7f8 + 0xC);
    let global_2 = read_f32(0x8037_7DD0);
    let global_3 = read_f32(platform::rel(0x807C_FE48usize));
    let global_4 = read_f32(platform::rel(0x807C_FE44usize));
    let field_7fc = read_f32(this + 0x7FC);
    let field_b0 = read_f32(this + 0xB0);
    let global_5 = read_f32(platform::rel(0x807C_FE24usize));
    let field_b4 = read_f32(this + 0xB4);
    let global_6 = read_f32(0x8037_7DC8);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x14, global_6);
    write_f32(stack + 0x1C, global_2);
    write_f32(stack + 0x18, fadds(f64::from((f64::from(global_4) * f64::from(field_7fc)) as f32), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(field_c_2), f64::from(field_c)))) as f32)));
    write_f32(this + 0x7FC, fadds(f64::from((f64::from(global_4) * f64::from(field_7fc)) as f32), f64::from((f64::from(global_3) * f64::from(fadds(f64::from(field_c_2), f64::from(field_c)))) as f32)));
    write_f32(stack + 0x24, fadds(f64::from(field_b0), f64::from(global_5)));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_102, field_100, field_ac, fadds(f64::from(field_b0), f64::from(global_5)), field_b4, global_6, (f64::from(global_4) * f64::from(field_7fc)) as f32, field_b0, global_2);
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, local_1c, local_20, local_24);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x30) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    let local_16 = u32::from(read_u16(stack + 0xE));
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 8, local_18 as u16);
    write_u16(stack + 4, local_16 as u16);
    write_u16(stack, local_14 as u16);
    call5(0x8016_EF50, (this + 0x7C) as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32, local_16);
    call2(0x8016_A170, (this + 0x73C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x73C) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x73C) as u32, 0);
    call2(0x8016_A170, (this + 0x77C) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x77C) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x77C) as u32, 0);
    let global_7 = read_f32(platform::rel(0x807C_FDCCusize));
    let global_8 = read_f32(platform::rel(0x807C_FDC8usize));
    let method_call = platform::guest_fn!(0x800F_6910, fn(u32, f32, f32) -> u32);
    let result_16 = method_call(this as u32, global_7, global_8);
    result_16
}

/// Calls `0x800F7CA0`.
///
/// # Original (untabled)
/// - Address: `0x80790C30` (`d_basesNP`), 12 bytes.
pub unsafe fn call_800f7ca0_80790c30(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x807C_FDC0usize));
    let method_call = platform::guest_fn!(0x800F_7CA0, fn(u32, f32) -> u32);
    let result = method_call(arg3, global);
    result
}

/// Calls `0x800F7DA0`.
///
/// # Original (untabled)
/// - Address: `0x80790C40` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800f7da0_80790c40(arg3: u32) -> u32 {
    let result = call1(0x800F_7DA0, arg3);
    result
}

/// Calls `0x800F8230`.
///
/// # Original (untabled)
/// - Address: `0x80790C50` (`d_basesNP`), 80 bytes.
pub unsafe fn call_800f8230_80790c50(this: usize, arg4: u32) -> u32 {
    let result = call1(0x800F_8230, this as u32);
    if result == 0 {
        if arg4 != 0xFFFF_FFFF {
            write_u8(this + 0x139, 1);
        }
    }
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80790CA0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80790ca0() -> f32 {
    let global = read_f32(platform::rel(0x807C_FDD0usize));
    global
}

/// Calls `0x800F85F0`.
///
/// # Original (untabled)
/// - Address: `0x80790F50` (`d_basesNP`), 96 bytes.
pub unsafe fn call_800f85f0_80790f50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FE4Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807C_FE10usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let global_3 = read_f32(platform::rel(0x807C_FDC4usize));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(global_2)));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(0x800F_85F0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, stack as u32, platform::rel(0x807C_FDF8u32), platform::rel(0x807C_FDC0u32), global_3, fadds(f64::from(field_ac), f64::from(global_2)), field_b4);
    result
}

/// Calls `0x800F8680`.
///
/// # Original (untabled)
/// - Address: `0x80790FB0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800f8680_80790fb0(arg3: u32) -> u32 {
    let result = call2(0x800F_8680, arg3, 0x7D0);
    result
}

/// Calls `0x801038F0`.
///
/// # Original (untabled)
/// - Address: `0x80790FC0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_801038f0_80790fc0(this: usize) -> u32 {
    let object_7f4 = read_u32(this + 0x7F4) as usize;
    write_u32(object_7f4 + 0x3C, platform::rel(0x807C_FE30u32));
    let global = read_f32(platform::rel(0x807C_FE38usize));
    let field_7f4 = read_u32(this + 0x7F4);
    let method_call = platform::guest_fn!(0x8010_38F0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call(field_7f4, 1, 0xFFFF_FFFF, platform::rel(0x807C_FDC0u32), global);
    result
}

/// Calls `0x801037C0`.
///
/// # Original (untabled)
/// - Address: `0x80790FF0` (`d_basesNP`), 88 bytes.
pub unsafe fn call_801037c0_80790ff0(this: usize) -> u32 {
    let field_7f4 = read_u32(this + 0x7F4);
    let result = call1(0x8010_37C0, field_7f4);
    let chosen: u32;
    if result != 0 {
        let object_7f4 = read_u32(this + 0x7F4) as usize;
        write_u32(object_7f4 + 0x3C, platform::rel(0x807C_FE28u32));
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Returns -6000.
///
/// # Original (untabled)
/// - Address: `0x80791050` (`d_basesNP`), 8 bytes.
pub unsafe fn return_minus_6000_80791050() -> u32 {
    0xFFFF_E890
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80791060` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80791060() -> f32 {
    let global = read_f32(platform::rel(0x807C_FE14usize));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80791070` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801680e0_80791070(arg3: u32) -> u32 {
    let result = call1(0x8016_80E0, arg3.wrapping_add(0x704));
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x807910F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_807910f0() -> u32 {
    0
}

/// Returns 50.
///
/// # Original (untabled)
/// - Address: `0x80791100` (`d_basesNP`), 8 bytes.
pub unsafe fn return_50_80791100() -> u32 {
    0x32
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80791110` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80791110() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FE50usize));
    let global_2 = read_f32(platform::rel(0x807C_FE54usize));
    let global_3 = read_f32(platform::rel(0x807C_FE58usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_AD1Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_AD28usize), global);
    write_f32(platform::rel(0x8081_AD2Cusize), global_2);
    write_f32(platform::rel(0x8081_AD30usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_11A0u32), platform::rel(0x8083_2E28u32), platform::rel(0x8081_AD10u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E34usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807911A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807911a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_AD10u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807911C0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807911c0() -> u32 {
    let result = call1(0x8016_28C0, 0x288);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_11F0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80791280` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_80791280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1B8), platform::rel(0x8064_B270u32), 0x38, 3);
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
/// - Address: `0x807913A0` (`d_basesNP`), 232 bytes.
pub unsafe fn run_member_807913a0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    let field_264 = read_u32(this + 0x264);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_264.wrapping_mul(0xC).wrapping_add(platform::rel(0x807C_FE64u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807C_FE64u32));
    let field_184 = read_u32(this + 0x184);
    let global = read_u32(0x8042_A18C);
    call3(0x8010_06C0, global, field_184, (this + 0xAC) as u32);
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x1C) as usize;
    call1(method, (this + 0x1AC) as u32);
    call1(platform::rel(0x8079_1610usize), this as u32);
    let global_2 = read_f32(platform::rel(0x8083_2E48usize));
    write_f32(this + 0x26C, global_2);
    let global_3 = read_f32(platform::rel(0x8083_2E4Cusize));
    write_f32(this + 0x270, global_3);
    let global_4 = read_f32(platform::rel(0x8083_2E50usize));
    write_f32(this + 0x274, global_4);
    let global_5 = read_f32(platform::rel(0x8083_2E54usize));
    write_f32(this + 0x278, global_5);
    let global_6 = read_f32(platform::rel(0x8083_2E58usize));
    write_f32(this + 0x27C, global_6);
    let global_7 = read_f32(platform::rel(0x8083_2E5Cusize));
    write_f32(this + 0x280, global_7);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80791490` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80791490(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807914C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807914c0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807918C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807918c0() {
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80791D20` (`d_basesNP`), 232 bytes.
pub unsafe fn call_80600160_80791d20() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807C_FE84usize));
    let global_3 = read_f32(platform::rel(0x807C_FE88usize));
    let global_4 = read_f32(platform::rel(0x807C_FE8Cusize));
    write_u32(platform::rel(0x8081_AEDCusize), global);
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global_3);
    write_f32(stack + 0x20, global_4);
    write_f32(platform::rel(0x8081_AEE8usize), global_2);
    write_f32(platform::rel(0x8081_AEECusize), global_3);
    write_f32(platform::rel(0x8081_AEF0usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_1E10u32), platform::rel(0x8083_2E38u32), platform::rel(0x8081_AED0u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2E60usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E44usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_FE7Cusize));
        let global_8 = read_f32(platform::rel(0x807C_FE94usize));
        let global_9 = read_f32(platform::rel(0x807C_FE90usize));
        write_f32(stack + 0xC, global_7);
        write_f32(stack + 0x10, global_9);
        write_f32(stack + 0x14, global_8);
        write_f32(platform::rel(0x8083_2E48usize), global_7);
        write_f32(platform::rel(0x8083_2E4Cusize), global_9);
        write_f32(platform::rel(0x8083_2E50usize), global_8);
        write_f32(stack, global_7);
        write_f32(stack + 4, global_7);
        write_f32(stack + 8, global_8);
        write_f32(platform::rel(0x8083_2E54usize), global_7);
        write_f32(platform::rel(0x8083_2E58usize), global_7);
        write_f32(platform::rel(0x8083_2E5Cusize), global_8);
        write_u8(platform::rel(0x8083_2E60usize), 1);
        chosen = platform::rel(0x8083_2E48u32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80791E10` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80791e10() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_AED0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80791E30` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80791e30() -> u32 {
    let result = call1(0x8016_28C0, 0x7C0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_1E60usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80791F20` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_802dca98_80791f20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x770), platform::rel(0x8064_B270u32), 0x38, 1);
        call2(0x8016_6A70, arg3.wrapping_add(0x744), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x704), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x6E8), 0xFFFF_FFFF);
        call2(0x800F_74A0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80791FC0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_80792110_80791fc0(this: usize) -> u32 {
    call1(platform::rel(0x8079_2110usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807C_FF54usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    write_u32(this + 0x6C0, platform::rel(0x807C_FEA8u32));
    let method_call = platform::guest_fn!(platform::rel(0x8079_2320usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x807C_FEA8u32), field_b4, field_b0, field_ac);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xC8) as usize;
    call1(method, this as u32);
    write_u32(this + 0x6CC, 0);
    write_u8(this + 0x7A8, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80792050` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800f6920_80792050(this: usize) -> u32 {
    let object_704 = read_u32(this + 0x704) as usize;
    let method = read_u32(object_704 + 0x14) as usize;
    call1(method, (this + 0x704) as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807920A0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_807920a0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_6fc = read_u32(this + 0x6FC);
    if field_6fc != result {
        let object_770 = read_u32(this + 0x770) as usize;
        let method_2 = read_u32(object_770 + 0x10) as usize;
        call1(method_2, (this + 0x770) as u32);
        let object_704 = read_u32(this + 0x704) as usize;
        let method = read_u32(object_704 + 0x10) as usize;
        call1(method, (this + 0x704) as u32);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80792460` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_800f7da0_80792460(arg3: u32) -> u32 {
    let result = call1(0x800F_7DA0, arg3);
    if result != 0 {
        call1(0x800F_8AD0, arg3);
        call1(0x800F_8A80, arg3);
    }
    result
}

/// Calls `0x800F8230`.
///
/// # Original (untabled)
/// - Address: `0x807924C0` (`d_basesNP`), 80 bytes.
pub unsafe fn call_800f8230_807924c0(this: usize, arg4: u32) -> u32 {
    let result = call1(0x800F_8230, this as u32);
    if result == 0 {
        if arg4 != 0xFFFF_FFFF {
            write_u8(this + 0x139, 1);
        }
    }
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80792510` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80792510() -> f32 {
    let global = read_f32(platform::rel(0x807C_FEB8usize));
    global
}

/// Calls `0x800F85F0`.
///
/// # Original (untabled)
/// - Address: `0x807927F0` (`d_basesNP`), 116 bytes.
pub unsafe fn call_800f85f0_807927f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FF68usize));
    let global_2 = read_f32(platform::rel(0x807C_FEF8usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let global_3 = read_f32(platform::rel(0x807C_FEACusize));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(global_2)));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(0x800F_85F0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, stack as u32, platform::rel(0x807C_FEE0u32), platform::rel(0x807C_FEA8u32), global_3, fadds(f64::from(field_ac), f64::from(global_2)), field_b4);
    write_u8(this + 0x7A8, 1);
    result
}

/// Calls `0x800F8680`.
///
/// # Original (untabled)
/// - Address: `0x80792870` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800f8680_80792870(arg3: u32) -> u32 {
    let result = call2(0x800F_8680, arg3, 0x7D0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80792880` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80792880() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80792890` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_800f69f0_80792890(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_FED8usize));
    let global_2 = read_f32(platform::rel(0x807C_FEACusize));
    let global_3 = read_f32(platform::rel(0x807C_FEDCusize));
    let global_4 = read_f32(platform::rel(0x807C_FED0usize));
    let method_call = platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, 0, 0x14, 0x8037_7DE0, global_4, (f64::from(global) * f64::from(global_2)) as f32, (f64::from(global_3) * f64::from(global_2)) as f32);
    write_u32(this + 0x6D4, 1);
    write_u8(this + 0x7A8, 1);
    let result_2 = call1(0x800F_8AD0, this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80792910` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_800f6ab0_80792910(this: usize) -> u32 {
    let field_6d4 = read_u32(this + 0x6D4);
    if (field_6d4 as i32) <= 0 {
        write_u8(this + 0x7A8, 0);
        return 1;
    }
    let result = call1(0x800F_6AB0, this as u32);
    if result == 0 {
        return 0;
    }
    let global = read_u32(0x8042_A26C);
    call5(0x8010_3390, global, 0xC, (this + 0xAC) as u32, 0, 0);
    let field_6d4_2 = read_u32(this + 0x6D4);
    write_u32(this + 0x6D4, field_6d4_2.wrapping_sub(1));
    if field_6d4_2.wrapping_sub(1) == 0 {
        write_u8(this + 0x7A8, 0);
        return 1;
    }
    let global_2 = read_f32(platform::rel(0x807C_FED8usize));
    let global_3 = read_f32(platform::rel(0x807C_FEACusize));
    let global_4 = read_f32(platform::rel(0x807C_FEDCusize));
    let global_5 = read_f32(platform::rel(0x807C_FED0usize));
    let method_call = platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, 0, 0x14, 0x8037_7DE0, global_5, (f64::from(global_2) * f64::from(global_3)) as f32, (f64::from(global_4) * f64::from(global_3)) as f32);
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x807929E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_807929e0() -> u32 {
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807929F0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807929f0() -> f32 {
    let global = read_f32(platform::rel(0x807C_FEFCusize));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80792A00` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801680e0_80792a00(arg3: u32) -> u32 {
    let result = call1(0x8016_80E0, arg3.wrapping_add(0x770));
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80792F30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80792f30() -> u32 {
    0
}

/// Returns 50.
///
/// # Original (untabled)
/// - Address: `0x80792F40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_50_80792f40() -> u32 {
    0x32
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80792F50` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80792f50() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_FF70usize));
    let global_2 = read_f32(platform::rel(0x807C_FF74usize));
    let global_3 = read_f32(platform::rel(0x807C_FF78usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_B094usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_B0A0usize), global);
    write_f32(platform::rel(0x8081_B0A4usize), global_2);
    write_f32(platform::rel(0x8081_B0A8usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_2FE0u32), platform::rel(0x8083_2E68u32), platform::rel(0x8081_B088u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E74usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80792FE0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80792fe0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_B088u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80793000` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80793000() -> u32 {
    let result = call1(0x8016_28C0, 0x870);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_3030usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x807930D0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_807930d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807931A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_807932f0_807931a0(this: usize) -> u32 {
    call1(platform::rel(0x8079_32F0usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807D_0010usize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    let method_call = platform::guest_fn!(0x8016_A000, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x70C) as u32, (this + 0x6E8) as u32, field_b4, field_b0, field_ac);
    write_u32(this + 0x6C0, platform::rel(0x807C_FFA8u32));
    call2(platform::rel(0x8079_3470usize), this as u32, platform::rel(0x807C_FFA8u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xC8) as usize;
    call1(method, this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793230` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800f6920_80793230(this: usize) -> u32 {
    let object_70c = read_u32(this + 0x70C) as usize;
    let method = read_u32(object_70c + 0x14) as usize;
    call1(method, (this + 0x70C) as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793280` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_80793280(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_704 = read_u32(this + 0x704);
    if field_704 != result {
        let object_74c = read_u32(this + 0x74C) as usize;
        let method_2 = read_u32(object_74c + 0x10) as usize;
        call1(method_2, (this + 0x74C) as u32);
        let object_70c = read_u32(this + 0x70C) as usize;
        let method = read_u32(object_70c + 0x10) as usize;
        call1(method, (this + 0x70C) as u32);
    }
    1
}

/// Calls `0x800F8820`.
///
/// # Original (untabled)
/// - Address: `0x80793450` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800f8820_80793450(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x807D_0018usize));
    let global_2 = read_f32(platform::rel(0x807C_FFB4usize));
    let global_3 = read_f32(platform::rel(0x807C_FFB0usize));
    let method_call = platform::guest_fn!(0x800F_8820, fn(u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(arg3, arg3.wrapping_add(0x70C), platform::rel(0x807C_FFA8u32), global, global_2, global_3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793510` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_800f7ca0_80793510(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_FFA8usize));
    let method_call = platform::guest_fn!(0x800F_7CA0, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    let field_6e0 = read_u32(this + 0x6E0);
    let chosen: u32;
    if (field_6e0 as i32) < 0 {
        let global_2 = read_u32(0x8042_A26C);
        let result_2 = call5(0x8010_3420, global_2, 9, (this + 0xAC) as u32, 0, 0);
        write_u32(this + 0x6E0, result_2);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800F8230`.
///
/// # Original (untabled)
/// - Address: `0x807935D0` (`d_basesNP`), 80 bytes.
pub unsafe fn call_800f8230_807935d0(this: usize, arg4: u32) -> u32 {
    let result = call1(0x800F_8230, this as u32);
    if result == 0 {
        if arg4 != 0xFFFF_FFFF {
            write_u8(this + 0x139, 1);
        }
    }
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80793620` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80793620() -> f32 {
    let global = read_f32(platform::rel(0x807C_FFB8usize));
    global
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807938D0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_80168520_807938d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8016_8520, (this + 0x70C) as u32, 0);
    let object_70c = read_u32(this + 0x70C) as usize;
    let method = read_u32(object_70c + 0x18) as usize;
    call2(method, (this + 0x70C) as u32, (this + 0x82C) as u32);
    let global = read_f32(platform::rel(0x807D_001Cusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    method_call((this + 0x82C) as u32, global);
    let global_2 = read_f32(platform::rel(0x807D_0014usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x82C) as u32, global_2);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x807D_0020usize));
    let global_4 = read_f32(platform::rel(0x807C_FFF8usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let global_5 = read_f32(platform::rel(0x807C_FFACusize));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(global_4)));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global_3)));
    let method_call = platform::guest_fn!(0x800F_85F0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, stack as u32, platform::rel(0x807C_FFE0u32), platform::rel(0x807C_FFA8u32), global_5, fadds(f64::from(field_ac), f64::from(global_4)), field_b4);
    result_5
}

/// Calls `0x800F8680`.
///
/// # Original (untabled)
/// - Address: `0x80793990` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800f8680_80793990(arg3: u32) -> u32 {
    let result = call2(0x800F_8680, arg3, 0x3E8);
    result
}

/// Returns -11833.
///
/// # Original (untabled)
/// - Address: `0x807939A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_minus_11833_807939a0() -> u32 {
    0xFFFF_D1C7
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807939B0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807939b0() -> f32 {
    let global = read_f32(platform::rel(0x807C_FFFCusize));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x807939C0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801680e0_807939c0(arg3: u32) -> u32 {
    let result = call1(0x8016_80E0, arg3.wrapping_add(0x74C));
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793B20` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8023b300_80793b20(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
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
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x8081_B348u32));
    let chosen_2: u32;
    if result_2 == 0 {
        call2(0x8024_1710, arg5, stack as u32);
        let field_4 = read_u32(this + 4);
        let method_call = platform::guest_fn!(platform::rel(0x8079_39D0usize), fn(u32) -> f32);
        let result_4 = method_call(field_4);
        let local_8 = read_f32(stack);
        write_f32(stack, fadds(f64::from(local_8), f64::from(result_4)));
        let result_5 = call2(0x8024_1AA0, arg5, stack as u32);
        chosen_2 = result_5;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80793C60` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80793c60() -> u32 {
    0
}

/// Returns 50.
///
/// # Original (untabled)
/// - Address: `0x80793C70` (`d_basesNP`), 8 bytes.
pub unsafe fn return_50_80793c70() -> u32 {
    0x32
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80793C80` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_80793c80() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_0028usize));
    let global_2 = read_f32(platform::rel(0x807D_002Cusize));
    let global_3 = read_f32(platform::rel(0x807D_0030usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_B29Cusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_B2A8usize), global);
    write_f32(platform::rel(0x8081_B2ACusize), global_2);
    write_f32(platform::rel(0x8081_B2B0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_3D10u32), platform::rel(0x8083_2E78u32), platform::rel(0x8081_B290u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E84usize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80793D10` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80793d10() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_B290u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80793D30` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80793d30() -> u32 {
    let result = call1(0x8016_28C0, 0x354);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_3D60usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80793FA0` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_802b9210_80793fa0(this: usize) -> u32 {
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
    write_u32(this + 0x350, result);
    write_u32(result.wrapping_add(0x18) as usize, platform::rel(0x8081_B544u32));
    let global = read_u16(platform::rel(0x8081_B544usize)) as i16 as u32;
    write_u32(result.wrapping_add(4) as usize, global.wrapping_sub(1));
    let global_2 = read_u16(platform::rel(0x8081_B546usize)) as i16 as u32;
    write_u32(result.wrapping_add(8) as usize, global_2);
    call3(platform::rel(0x8079_4190usize), this as u32, global, platform::rel(0x8081_B4ECu32));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_3 = read_f32(platform::rel(0x807D_003Cusize));
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global_3);
    let method_call = platform::guest_fn!(0x8016_A000, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x1AC) as u32, (this + 0x348) as u32, field_b4, field_b0, field_ac);
    call2(0x8016_A000, (this + 0x1EC) as u32, (this + 0x348) as u32);
    call1(platform::rel(0x8079_4540usize), this as u32);
    call2(platform::rel(0x8079_4480usize), this as u32, (this + 0x1AC) as u32);
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80794090` (`d_basesNP`), 184 bytes.
pub unsafe fn run_member_80794090(this: usize) -> u32 {
    let object_350 = read_u32(this + 0x350) as usize;
    let vtable = read_u32(object_350) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    call1(method, object_350 as u32);
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result_2 = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result_2, field_164);
    let field_32c = read_u32(this + 0x32C);
    let (member, receiver) =
        ptmf_scall_target(this, Descriptor::new(field_32c.wrapping_mul(0xC).wrapping_add(platform::rel(0x807D_0040u32)) as usize));
    call2(member, receiver as u32, platform::rel(0x807D_0040u32));
    call1(platform::rel(0x8079_4630usize), this as u32);
    call1(platform::rel(0x8079_4400usize), this as u32);
    write_u8(this + 0x340, 1);
    call2(platform::rel(0x8079_4480usize), this as u32, (this + 0x1AC) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80794150` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80794150(this: usize) -> u32 {
    let object_1ac = read_u32(this + 0x1AC) as usize;
    let method = read_u32(object_1ac + 0x14) as usize;
    call1(method, (this + 0x1AC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80794180` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80794180() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807945A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807945a0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807945B0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_807948a0_807945b0(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        if arg5 != 0 {
            if arg4 == 2 {
                call1(platform::rel(0x8079_48A0usize), this as u32);
            }
        }
        let chosen_2: u32;
        if arg4 == 2 {
            let result_2 = call1(platform::rel(0x8079_4980usize), this as u32);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80794F10` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8023b300_80794f10(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8023_B300, arg6);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x8081_B5C8u32));
    let chosen_2: u32;
    if result_2 == 0 {
        let object_4 = read_u32(this + 4) as usize;
        let field_340 = u32::from(read_u8(object_4 + 0x340));
        let chosen_3: u32;
        if field_340 != 0 {
            let field_33c = read_f32(object_4 + 0x33C);
            let field_338 = read_f32(object_4 + 0x338);
            let field_334 = read_f32(object_4 + 0x334);
            write_f32(stack, field_334);
            write_f32(stack + 4, field_338);
            write_f32(stack + 8, field_33c);
            let method_call = platform::guest_fn!(0x8024_1BE0, fn(u32, u32, u32, f32, f32) -> u32);
            let result_3 = method_call(arg5, stack as u32, object_4 as u32, field_338, field_33c);
            chosen_3 = result_3;
        } else {
            call3(0x8024_18B0, arg5, (stack + 0xC) as u32, object_4 as u32);
            let object_4_2 = read_u32(this + 4) as usize;
            let local_14 = read_f32(stack + 0xC);
            write_f32(object_4_2 + 0x334, local_14);
            let local_18 = read_f32(stack + 0x10);
            write_f32(object_4_2 + 0x338, local_18);
            let local_1c = read_f32(stack + 0x14);
            write_f32(object_4_2 + 0x33C, local_1c);
            chosen_3 = object_4_2 as u32;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x80794FE0` (`d_basesNP`), 260 bytes.
pub unsafe fn call_80600160_80794fe0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_CF6C);
    let global_2 = read_f32(platform::rel(0x807D_0068usize));
    let global_3 = read_f32(platform::rel(0x807D_006Cusize));
    let global_4 = read_f32(platform::rel(0x807D_0070usize));
    write_u32(platform::rel(0x8081_B4ACusize), global);
    write_f32(stack + 0x24, global_2);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_4);
    write_f32(platform::rel(0x8081_B4B8usize), global_2);
    write_f32(platform::rel(0x8081_B4BCusize), global_3);
    write_f32(platform::rel(0x8081_B4C0usize), global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_50F0u32), platform::rel(0x8083_2E88u32), platform::rel(0x8081_B4A0u32), global_3, global_2);
    let global_5 = u32::from(read_u8(platform::rel(0x8083_2E98usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2E94usize), global_6);
    let chosen: u32;
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807D_0058usize));
        let global_8 = read_f32(platform::rel(0x807D_0074usize));
        let global_9 = read_f32(platform::rel(0x807D_0078usize));
        write_f32(stack + 0x18, global_7);
        write_f32(stack + 0x1C, global_8);
        write_f32(stack + 0x20, global_7);
        write_f32(platform::rel(0x8081_B4F0usize), global_7);
        write_f32(platform::rel(0x8081_B4F4usize), global_8);
        write_f32(platform::rel(0x8081_B4F8usize), global_7);
        write_f32(stack + 0xC, global_7);
        write_f32(stack + 0x10, global_8);
        write_f32(stack + 0x14, global_7);
        write_f32(platform::rel(0x8081_B50Cusize), global_7);
        write_f32(platform::rel(0x8081_B510usize), global_8);
        write_f32(platform::rel(0x8081_B514usize), global_7);
        write_f32(stack, global_7);
        write_f32(stack + 4, global_9);
        write_f32(stack + 8, global_7);
        write_f32(platform::rel(0x8081_B528usize), global_7);
        write_f32(platform::rel(0x8081_B52Cusize), global_9);
        write_f32(platform::rel(0x8081_B530usize), global_7);
        write_u8(platform::rel(0x8083_2E98usize), 1);
        chosen = platform::rel(0x8081_B4ECu32);
    } else {
        chosen = global_6;
    }
    chosen
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807950F0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807950f0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_B4A0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80795110` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80795110() -> u32 {
    let result = call1(0x8016_28C0, 0x30C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_5140usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80795210` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_800d6e00_80795210(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        write_u32(this + 0x60, platform::rel(0x8081_BD78u32));
        write_u32(0x8042_A1A0, 0);
        let object_29c = read_u32(this + 0x29C) as usize;
        if (object_29c as u32) != 0 {
            if (object_29c as u32) != 0 {
                let object_4 = read_u32(object_29c + 4) as usize;
                let method = read_u32(object_4 + 8) as usize;
                call3(method, object_29c as u32, 1, platform::rel(0x8081_BD78u32));
            }
        }
        call2(0x800D_6E00, (this + 0x1CC) as u32, 0xFFFF_FFFF);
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

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807952E0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016f430_807952e0(this: usize) -> u32 {
    write_u16(this + 0x102, 0);
    call1(0x8016_F430, 0);
    call1(platform::rel(0x8079_62B0usize), this as u32);
    call1(platform::rel(0x8079_54C0usize), this as u32);
    write_u8(this + 0x124, 1);
    call1(platform::rel(0x8079_5D00usize), this as u32);
    call1(platform::rel(0x8079_5550usize), this as u32);
    call1(platform::rel(0x8079_6850usize), this as u32);
    call1(platform::rel(0x8079_55D0usize), this as u32);
    call1(platform::rel(0x8079_9F10usize), this as u32);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80795360` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80795620_80795360(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x2D0, field_ac);
    write_f32(this + 0x2D4, field_b0);
    write_f32(this + 0x2D8, field_b4);
    let method_call = platform::guest_fn!(platform::rel(0x8079_5620usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_b0, field_ac);
    call1(platform::rel(0x8079_5920usize), this as u32);
    call1(platform::rel(0x8079_5A20usize), this as u32);
    call1(platform::rel(0x8079_5AA0usize), this as u32);
    let field_22c = read_u32(this + 0x22C);
    let global = read_u32(0x8042_A18C);
    let field_230 = read_u32(this + 0x230);
    let result_5 = call3(platform::rel(0x8077_5730usize), global, field_22c, field_230);
    if result_5 == 0 {
        let object_29c = read_u32(this + 0x29C) as usize;
        let field_78 = read_u32(object_29c + 0x78);
        if field_78 & 0x10 != 0 {
            let field_70 = read_u32(object_29c + 0x70);
            if field_70 & 0x20 == 0 {
                if field_70 & 0x40 == 0 {
                    let result_6 = call1(platform::rel(0x8079_A3E0usize), this as u32);
                    write_u32(this + 0x240, result_6);
                }
            }
        }
    }
    let field_29c = read_u32(this + 0x29C);
    call1(platform::rel(0x80C5_60B0usize), field_29c);
    let result_8 = call1(platform::rel(0x8079_BDF0usize), this as u32);
    if result_8 != 0 {
        call1(0x8010_1110, result_8);
    }
    call1(platform::rel(0x8079_5C40usize), this as u32);
    write_u8(this + 0x258, 0);
    write_u8(this + 0x259, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80795440` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800d7020_80795440(this: usize) -> u32 {
    call1(0x800D_7020, (this + 0x1CC) as u32);
    let field_1a8 = u32::from(read_u8(this + 0x1A8));
    if field_1a8 != 0 {
        let global = read_f32(platform::rel(0x807D_00C8usize));
        let global_2 = read_f32(0x8031_D3B4);
        let field_dc = read_f32(this + 0xDC);
        if field_dc > (f64::from(global) * f64::from(global_2)) as f32 {
            let method_call = platform::guest_fn!(0x800F_6920, fn(u32, u32, f32, f32) -> u32);
            method_call(this as u32, 1, global, field_dc);
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807954B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807954b0() -> u32 {
    1
}

/// Runs 28 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80796AA0` (`d_basesNP`), 588 bytes.
pub unsafe fn step_through_8079b120_80796aa0(this: usize) -> u32 {
    let result = call1(platform::rel(0x8079_B120usize), this as u32);
    let chosen: u32;
    if result != 0 {
        let global = read_u32(0x8042_A1AC);
        let result_2 = call1(platform::rel(0x807A_7FB0usize), global);
        let chosen_2: u32;
        if result_2 == 0 {
            let result_3 = call1(platform::rel(0x807A_7F80usize), global);
            if result_3 != 0 {
                let field_288 = read_u32(this + 0x288);
                write_u32(this + 0x28C, 4);
                write_u32(this + 0x288, 4);
                let result_4 = call1(platform::rel(0x8079_B720usize), this as u32);
                let result_5 = call2(platform::rel(0x8079_6CF0usize), this as u32, result_4);
                let field_259 = u32::from(read_u8(this + 0x259));
                let chosen_3: u32;
                if field_259 & 0x10 != 0 {
                    let result_6 = call1(platform::rel(0x8079_6DC0usize), this as u32);
                    chosen_3 = result_6;
                } else {
                    let field_288_2 = read_u32(this + 0x288);
                    let chosen_4: u32;
                    if field_288_2 != 4 {
                        write_u32(this + 0x300, 0);
                        let result_7 = call1(platform::rel(0x8079_7190usize), this as u32);
                        chosen_4 = result_7;
                    } else {
                        chosen_4 = result_5;
                    }
                    chosen_3 = chosen_4;
                }
                let field_288_3 = read_u32(this + 0x288);
                if field_288_3 == 4 {
                    write_u32(this + 0x288, field_288);
                }
                return chosen_3;
            }
            let result_8 = call1(0x800F_D390, 0);
            let chosen_5: u32;
            if result_8 != 0 {
                chosen_5 = 0x800;
            } else {
                chosen_5 = 0x4000;
            }
            let pointer = read_u32(0x8042_A468) as usize;
            let vtable = read_u32(pointer) as usize;
            let method_3 = read_u32(vtable + 0x20) as usize;
            let result_9 = call2(method_3, pointer as u32, chosen_5);
            if result_9 != 0 {
                let pointer_2 = read_u32(platform::rel(0x8083_4470usize)) as usize;
                let object_534 = read_u32(pointer_2 + 0x534) as usize;
                let field_546 = u32::from(read_u8(pointer_2 + 0x546));
                let field_255 = u32::from(read_u8(object_534 + 0x255));
                if field_546 | field_255 != 0 {
                    write_u8(pointer_2 + 0x545, 1);
                }
                call3(platform::rel(0x8076_B0A0usize), object_534 as u32, field_546, pointer_2 as u32);
                let global_2 = read_u32(0x8042_A284);
                let global_3 = read_u32(0x8042_A1AC);
                let result_11 = call5(0x8010_16B0, global_3, 0x1E, this as u32, global_2, 0x80);
                return result_11;
            }
            call1(0x800F_D390, 0);
            let pointer_3 = read_u32(0x8042_A468) as usize;
            let vtable_2 = read_u32(pointer_3) as usize;
            let method_4 = read_u32(vtable_2 + 0x20) as usize;
            let result_13 = call2(method_4, pointer_3 as u32, 0x10);
            if result_13 != 0 {
                let global_4 = read_u32(0x8042_A1AC);
                let result_14 = call5(0x8010_16B0, global_4, 0x2F, 0, 0, 0x80);
                return result_14;
            }
            let global_5 = u32::from(read_u8(0x8031_D39C));
            if global_5 == 0 {
                let result_15 = call1(0x800F_D390, 0);
                let chosen_6: u32;
                if result_15 != 0 {
                    chosen_6 = 0x200;
                } else {
                    chosen_6 = 0x600;
                }
                let pointer_4 = read_u32(0x8042_A468) as usize;
                let vtable_3 = read_u32(pointer_4) as usize;
                let method_2 = read_u32(vtable_3 + 0x20) as usize;
                let result_16 = call2(method_2, pointer_4 as u32, chosen_6);
                if result_16 != 0 {
                    let global_6 = read_u32(0x8042_A1AC);
                    let result_17 = call5(0x8010_16B0, global_6, 0x31, 0, 0, 0x80);
                    return result_17;
                }
            }
            call1(0x800F_D390, 0);
            let pointer_5 = read_u32(0x8042_A468) as usize;
            let vtable_4 = read_u32(pointer_5) as usize;
            let method = read_u32(vtable_4 + 0x20) as usize;
            let result_19 = call2(method, pointer_5 as u32, 0x1000);
            if result_19 == 0 {
                let field_288_4 = read_u32(this + 0x288);
                write_u32(this + 0x28C, 4);
                write_u32(this + 0x288, 4);
                let result_20 = call1(platform::rel(0x8079_B720usize), this as u32);
                let result_21 = call2(platform::rel(0x8079_6CF0usize), this as u32, result_20);
                let field_259_2 = u32::from(read_u8(this + 0x259));
                let chosen_7: u32;
                if field_259_2 & 0x10 != 0 {
                    let result_22 = call1(platform::rel(0x8079_6DC0usize), this as u32);
                    chosen_7 = result_22;
                } else {
                    let field_288_5 = read_u32(this + 0x288);
                    let chosen_8: u32;
                    if field_288_5 != 4 {
                        write_u32(this + 0x300, 0);
                        let result_23 = call1(platform::rel(0x8079_7190usize), this as u32);
                        chosen_8 = result_23;
                    } else {
                        chosen_8 = result_21;
                    }
                    chosen_7 = chosen_8;
                }
                let field_288_6 = read_u32(this + 0x288);
                if field_288_6 == 4 {
                    write_u32(this + 0x288, field_288_4);
                }
                return chosen_7;
            }
            let global_7 = read_u32(0x8042_A1AC);
            let result_24 = call5(0x8010_16B0, global_7, 0x32, 0, 0, 0x80);
            chosen_2 = result_24;
        } else {
            let field_288_7 = read_u32(this + 0x288);
            write_u32(this + 0x28C, 4);
            write_u32(this + 0x288, 4);
            let result_25 = call1(platform::rel(0x8079_B720usize), this as u32);
            let result_26 = call2(platform::rel(0x8079_6CF0usize), this as u32, result_25);
            let field_259_3 = u32::from(read_u8(this + 0x259));
            let chosen_9: u32;
            if field_259_3 & 0x10 != 0 {
                let result_27 = call1(platform::rel(0x8079_6DC0usize), this as u32);
                chosen_9 = result_27;
            } else {
                let field_288_8 = read_u32(this + 0x288);
                let chosen_10: u32;
                if field_288_8 != 4 {
                    write_u32(this + 0x300, 0);
                    let result_28 = call1(platform::rel(0x8079_7190usize), this as u32);
                    chosen_10 = result_28;
                } else {
                    chosen_10 = result_26;
                }
                chosen_9 = chosen_10;
            }
            let field_288_9 = read_u32(this + 0x288);
            if field_288_9 == 4 {
                write_u32(this + 0x288, field_288_7);
            }
            chosen_2 = chosen_9;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x80797810`.
///
/// # Original (untabled)
/// - Address: `0x80797120` (`d_basesNP`), 100 bytes.
pub unsafe fn call_80797810_80797120(this: usize) -> u32 {
    let field_24c = read_u32(this + 0x24C);
    if (field_24c as i32) > 0 {
        let field_1e0 = u32::from(read_u16(this + 0x1E0));
        let field_108 = read_u16(this + 0x108) as i16 as u32;
        let field_106 = read_u16(this + 0x106) as i16 as u32;
        let field_10a = read_u16(this + 0x10A) as i16 as u32;
        write_u16(this + 0x108, (field_108.wrapping_add(field_1e0 as i16 as u32)) as u16);
        write_u16(this + 0x100, field_106 as u16);
        write_u16(this + 0x102, (field_108.wrapping_add(field_1e0 as i16 as u32)) as u16);
        write_u16(this + 0x104, field_10a as u16);
        write_u32(this + 0x24C, field_24c.wrapping_sub(1));
        return this as u32;
    }
    let field_1da = read_u16(this + 0x1DA) as i16 as u32;
    let field_106_2 = read_u16(this + 0x106) as i16 as u32;
    let field_10a_2 = read_u16(this + 0x10A) as i16 as u32;
    write_u16(this + 0x108, field_1da as u16);
    write_u16(this + 0x100, field_106_2 as u16);
    write_u16(this + 0x102, field_1da as u16);
    write_u16(this + 0x104, field_10a_2 as u16);
    let result = call3(platform::rel(0x8079_7810usize), this as u32, field_106_2, field_1da);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807972A0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_80797480_807972a0(this: usize) -> u32 {
    let field_288 = read_u32(this + 0x288);
    if field_288 != 0 {
        if field_288 == 1 {
            let result = call1(platform::rel(0x8079_7480usize), this as u32);
            return result;
        }
        if field_288 == 2 {
            let result_2 = call1(platform::rel(0x8079_75E0usize), this as u32);
            return result_2;
        }
        if field_288 == 3 {
            let result_3 = call1(platform::rel(0x8079_7700usize), this as u32);
            return result_3;
        }
        return this as u32;
    }
    let result_4 = call1(platform::rel(0x8079_7330usize), this as u32);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80798330` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_8006cc00_80798330(arg3: u32) -> u32 {
    call1(0x8006_CC00, arg3);
    let result_2 = call1(0x8006_CD40, arg3);
    result_2
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80798380` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_80100900_80798380(arg3: u32) -> u32 {
    let result = call1(0x8010_0900, arg3);
    let chosen: u32;
    if result == 0 {
        let global = read_u32(0x8042_A1AC);
        let result_2 = call1(0x8010_1090, 0x8043_0000);
        if result_2 == 0 {
            call5(0x8010_16B0, global, 0x27, 0, 0, 0x80);
        } else {
            call5(0x8010_16B0, global, 0x33, 0, 0, 0x80);
        }
        let result_5 = call1(platform::rel(0x8079_6A10usize), arg3);
        chosen = result_5;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80798420` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_800f57a0_80798420(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A18C) as usize;
    let field_22c = read_u32(this + 0x22C);
    let field_338c = read_u32(pointer + 0x338C);
    let result = call4(0x800F_57A0, ((pointer as u32).wrapping_add(field_338c.wrapping_mul(0x0001_6518))).wrapping_add(0x3394), field_22c, 0x400, pointer as u32);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(0x800F_B990, result);
        let chosen_2: u32;
        if result_2 != 0 {
            let field_22c_2 = read_u32(this + 0x22C);
            let result_3 = call2(platform::rel(0x8079_A4B0usize), this as u32, field_22c_2);
            let chosen_3: u32;
            if result_3 == 0 {
                let global = read_u32(0x8042_A1AC);
                call5(0x8010_16B0, global, 0x12, this as u32, 0, 0x80);
                let result_5 = call1(platform::rel(0x8079_84F0usize), this as u32);
                chosen_3 = result_5;
            } else {
                let global_2 = read_u32(0x8042_A1AC);
                call5(0x8010_16B0, global_2, 0x13, this as u32, 0, 0x80);
                let result_7 = call1(platform::rel(0x8079_84F0usize), this as u32);
                chosen_3 = result_7;
            }
            chosen_2 = chosen_3;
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
/// - Address: `0x80798500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80798500() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80798770` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_80160d10_80798770(this: usize) -> u32 {
    let field_2b4 = read_u32(this + 0x2B4);
    write_u32(this + 0x2B4, field_2b4.wrapping_sub(1));
    let chosen: u32;
    if (field_2b4.wrapping_sub(1) as i32) < 0 {
        let global = read_f32(platform::rel(0x807D_01A8usize));
        write_f32(this + 0x298, global);
        let global_2 = read_f32(0x8031_D45C);
        let method_call = platform::guest_fn!(0x8016_0D10, fn(u32, u32, u32, f32) -> u32);
        let result = method_call((this + 0xAC) as u32, (this + 0x1FC) as u32, 0x8031_D39C, global_2);
        let chosen_2: u32;
        if result != 0 {
            let result_2 = call1(platform::rel(0x8079_8410usize), this as u32);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079EAE0` (`d_basesNP`), 348 bytes.
pub unsafe fn step_through_800f6ab0_8079eae0(this: usize) -> u32 {
    let result = call1(0x800F_6AB0, this as u32);
    let chosen: u32;
    if result != 0 {
        let global = u32::from(read_u8(0x8042_A24D));
        if global != 1 {
            if global != 5 {
                if global != 7 {
                    let object_29c = read_u32(this + 0x29C) as usize;
                    let global_2 = read_f32(platform::rel(0x80C5_9328usize));
                    write_f32(object_29c + 0x190, global_2);
                    call2(0x800F_6CB0, this as u32, object_29c as u32);
                    let field_1fc = read_f32(this + 0x1FC);
                    let field_200 = read_f32(this + 0x200);
                    let field_204 = read_f32(this + 0x204);
                    write_f32(this + 0xAC, field_1fc);
                    write_f32(this + 0xB0, field_200);
                    write_f32(this + 0xB4, field_204);
                    write_f32(this + 0xB8, field_1fc);
                    write_f32(this + 0xBC, field_200);
                    write_f32(this + 0xC0, field_204);
                    write_u32(this + 0x240, 6);
                    write_u32(this + 0x23C, 6);
                    let method_call = platform::guest_fn!(platform::rel(0x8079_9960usize), fn(u32, u32, u32, f32, f32) -> u32);
                    method_call(this as u32, 0, 0xFFFF_FFFF, field_200, field_1fc);
                    let object_1d0 = read_u32(this + 0x1D0) as usize;
                    let field_22c = read_u32(this + 0x22C);
                    let field_151 = u32::from(read_u8(object_1d0 + 0x151));
                    let field_152 = u32::from(read_u8(object_1d0 + 0x152));
                    call4(platform::rel(0x8079_EE70usize), field_22c, (this + 0xAC) as u32, field_151, field_152);
                    write_u8(this + 0x294, 0);
                    let global_3 = read_f32(0x8031_D3B4);
                    write_f32(this + 0xDC, global_3);
                    write_f32(this + 0xE0, global_3);
                    write_f32(this + 0xE4, global_3);
                    return 1;
                }
            }
        }
        let field_29c = read_u32(this + 0x29C);
        call3(platform::rel(0x80C5_61E0usize), field_29c, 0x10, 0);
        let field_29c_2 = read_u32(this + 0x29C);
        let result_6 = call2(platform::rel(0x80C5_6B90usize), field_29c_2, 0x0040_0000);
        let field_29c_3 = read_u32(this + 0x29C);
        call3(platform::rel(0x80C5_6600usize), field_29c_3, result_6, (this + 0x1FC) as u32);
        let object_29c_2 = read_u32(this + 0x29C) as usize;
        let global_4 = read_f32(platform::rel(0x80C5_9328usize));
        write_f32(object_29c_2 + 0x190, global_4);
        call2(0x800F_6CB0, this as u32, object_29c_2 as u32);
        let field_1fc_2 = read_f32(this + 0x1FC);
        let field_200_2 = read_f32(this + 0x200);
        let field_204_2 = read_f32(this + 0x204);
        write_f32(this + 0xAC, field_1fc_2);
        write_f32(this + 0xB0, field_200_2);
        write_f32(this + 0xB4, field_204_2);
        write_f32(this + 0xB8, field_1fc_2);
        write_f32(this + 0xBC, field_200_2);
        write_f32(this + 0xC0, field_204_2);
        write_u32(this + 0x240, 6);
        write_u32(this + 0x23C, 6);
        let method_call = platform::guest_fn!(platform::rel(0x8079_9960usize), fn(u32, u32, u32, f32, f32) -> u32);
        method_call(this as u32, 0, 0xFFFF_FFFF, field_200_2, field_1fc_2);
        let object_1d0_2 = read_u32(this + 0x1D0) as usize;
        let field_22c_2 = read_u32(this + 0x22C);
        let field_151_2 = u32::from(read_u8(object_1d0_2 + 0x151));
        let field_152_2 = u32::from(read_u8(object_1d0_2 + 0x152));
        call4(platform::rel(0x8079_EE70usize), field_22c_2, (this + 0xAC) as u32, field_151_2, field_152_2);
        write_u8(this + 0x294, 0);
        let global_5 = read_f32(0x8031_D3B4);
        write_f32(this + 0xDC, global_5);
        write_f32(this + 0xE0, global_5);
        write_f32(this + 0xE4, global_5);
        chosen = 1;
    } else {
        let field_b0 = read_f32(this + 0xB0);
        let field_bc = read_f32(this + 0xBC);
        if field_b0 < field_bc {
            let field_250 = read_u32(this + 0x250);
            if field_250 != 6 {
                let global_6 = read_u32(0x8042_A1AC);
                let method_call = platform::guest_fn!(0x8010_1630, fn(u32, f32) -> u32);
                let result_11 = method_call(global_6, field_b0);
                if result_11 == 3 {
                    call3(platform::rel(0x8079_9960usize), this as u32, 5, 0xFFFF_FFFF);
                }
            }
        }
        chosen = 0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079F240` (`d_basesNP`), 32 bytes.
pub unsafe fn step_through_80799960_8079f240(arg3: u32, arg4: u32) -> u32 {
    if arg4 != 0 {
        let result = call3(platform::rel(0x8079_9960usize), arg3, 9, 0xFFFF_FFFF);
        return result;
    }
    let result_2 = call3(platform::rel(0x8079_9960usize), arg3, 0, 0xFFFF_FFFF);
    result_2
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x8079FAF0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_8079faf0() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_0278usize));
    let global_2 = read_f32(platform::rel(0x807D_027Cusize));
    let global_3 = read_f32(platform::rel(0x807D_0280usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_B744usize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_B750usize), global);
    write_f32(platform::rel(0x8081_B754usize), global_2);
    write_f32(platform::rel(0x8081_B758usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8079_FB80u32), platform::rel(0x8083_2EA0u32), platform::rel(0x8081_B738u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2EACusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8079FB80` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8079fb80() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_B738u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8079FBA0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8079fba0() -> u32 {
    let result = call1(0x8016_28C0, 0x79C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8079_FBD0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079FCE0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8079fe20_8079fce0(this: usize) -> u32 {
    call1(platform::rel(0x8079_FE20usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807D_0298usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x128, field_ac);
    write_f32(this + 0x12C, field_b0);
    write_f32(this + 0x130, field_b4);
    write_f32(this + 0x134, global);
    write_u32(this + 0x6C0, platform::rel(0x8081_BE40u32));
    let method_call = platform::guest_fn!(platform::rel(0x807A_0090usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8081_BE40u32), field_b4, field_b0, field_ac);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xC8) as usize;
    call1(method, this as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079FD60` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_800f6920_8079fd60(this: usize) -> u32 {
    let object_704 = read_u32(this + 0x704) as usize;
    let method = read_u32(object_704 + 0x14) as usize;
    call1(method, (this + 0x704) as u32);
    call2(0x800F_6920, this as u32, 1);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079FDB0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_8079fdb0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_6fc = read_u32(this + 0x6FC);
    if field_6fc != result {
        let object_744 = read_u32(this + 0x744) as usize;
        let method_2 = read_u32(object_744 + 0x10) as usize;
        call1(method_2, (this + 0x744) as u32);
        let object_704 = read_u32(this + 0x704) as usize;
        let method = read_u32(object_704 + 0x10) as usize;
        call1(method, (this + 0x704) as u32);
    }
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8079FF50` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_801c0bd0_8079ff50(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let object_704 = read_u32(this + 0x704) as usize;
    let method = read_u32(object_704 + 0x1C) as usize;
    call1(method, (this + 0x704) as u32);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807D_02A0usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x24, fadds(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_102, field_100, field_ac, fadds(f64::from(field_b0), f64::from(global)), field_b4);
    let local_18 = u32::from(read_u16(stack + 0x10));
    let local_16 = u32::from(read_u16(stack + 0xE));
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 8, local_18 as u16);
    write_u16(stack + 4, local_16 as u16);
    write_u16(stack, local_14 as u16);
    call5(0x8016_EF50, (this + 0x7C) as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32, local_16);
    write_f32(stack + 0x14, global);
    write_f32(stack + 0x18, -global);
    write_f32(stack + 0x1C, global);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, global, -global, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x30) as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x704) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x704) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x704) as u32, 0);
    let global_2 = read_f32(platform::rel(0x807D_02A4usize));
    let global_3 = read_f32(platform::rel(0x8081_BE48usize));
    let global_4 = read_f32(platform::rel(0x8081_BE4Cusize));
    let method_call = platform::guest_fn!(0x800F_6810, fn(u32, u32, f32, f32, f32, f32) -> u32);
    let result_9 = method_call(this as u32, platform::rel(0x8081_BE40u32), global_4, global_3, global_2, global_3);
    result_9
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A0760` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_0_807a0760(this: usize, _arg4: u32, arg5: u32) -> f32 {
    let field_7f7e40fc = read_f32(arg5.wrapping_mul(0xC).wrapping_add(platform::rel(0x8081_BF04u32)) as usize);
    let field_7f7e4100 = read_f32(arg5.wrapping_mul(0xC).wrapping_add(platform::rel(0x8081_BF00u32)) as usize);
    let field_7f7e4104 = read_f32(arg5.wrapping_mul(0xC).wrapping_add(platform::rel(0x8081_BEFCu32)) as usize);
    write_f32(this, field_7f7e4104);
    write_f32(this + 4, field_7f7e4100);
    write_f32(this + 8, field_7f7e40fc);
    field_7f7e4100
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A0790` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807a0790() -> f32 {
    let global = read_f32(platform::rel(0x8081_BE50usize));
    global
}

/// Calls `0x800F85F0`.
///
/// # Original (untabled)
/// - Address: `0x807A0A60` (`d_basesNP`), 96 bytes.
pub unsafe fn call_800f85f0_807a0a60(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_02A8usize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x8081_BE90usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let global_3 = read_f32(platform::rel(0x8081_BE44usize));
    write_f32(stack, fadds(f64::from(field_ac), f64::from(global_2)));
    write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(global)));
    let method_call = platform::guest_fn!(0x800F_85F0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, stack as u32, platform::rel(0x8081_BE78u32), platform::rel(0x8081_BE40u32), global_3, fadds(f64::from(field_ac), f64::from(global_2)), field_b4);
    result
}

/// Calls `0x800F8680`.
///
/// # Original (untabled)
/// - Address: `0x807A0AC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_800f8680_807a0ac0(arg3: u32) -> u32 {
    let global = read_u16(platform::rel(0x8081_BE8Cusize)) as i16 as u32;
    let result = call2(0x800F_8680, arg3, global);
    result
}

/// Writes fixed values, starting at `+0x794`.
///
/// # Original (untabled)
/// - Address: `0x807A0AD0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_794_807a0ad0(this: usize) {
    write_u32(this + 0x794, 0);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A0AE0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_807a0bd0_807a0ae0(this: usize) -> u32 {
    let field_794 = read_u32(this + 0x794);
    if field_794 == 0 {
        call2(platform::rel(0x807A_0BD0usize), this as u32, 1);
        write_u32(this + 0x794, 1);
        return 0;
    }
    if field_794 == 1 {
        let result_2 = call1(platform::rel(0x807A_0D30usize), this as u32);
        if result_2 != 0 {
            write_u32(this + 0x794, 2);
            return 0;
        }
        return 0;
    }
    if field_794 == 2 {
        let global = read_u32(0x8042_A1A0);
        call2(0x8010_1230, global, 1);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x8C) as usize;
        call1(method, this as u32);
        write_u32(this + 0x794, 3);
        return 0;
    }
    if field_794 == 3 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x90) as usize;
        let result_5 = call1(method_2, this as u32);
        if result_5 != 0 {
            write_u32(this + 0x794, 4);
            return 0;
        }
        return 0;
    }
    if field_794 == 4 {
        return 1;
    }
    0
}

/// Calls `0x801611C0`.
///
/// # Original (untabled)
/// - Address: `0x807A0F90` (`d_basesNP`), 84 bytes.
pub unsafe fn call_801611c0_807a0f90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_78c = read_f32(this + 0x78C);
    let field_b4 = read_f32(this + 0xB4);
    let field_784 = read_f32(this + 0x784);
    let field_ac = read_f32(this + 0xAC);
    let field_788 = read_f32(this + 0x788);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 8, fsubs(f64::from(field_78c), f64::from(field_b4)));
    write_f32(stack, fsubs(f64::from(field_784), f64::from(field_ac)));
    write_f32(stack + 4, fsubs(f64::from(field_788), f64::from(field_b0)));
    let method_call = platform::guest_fn!(0x8016_11C0, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fsubs(f64::from(field_784), f64::from(field_ac)), fsubs(f64::from(field_78c), f64::from(field_b4)), field_788);
    result as i16 as u32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A0FF0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807a0ff0() -> f32 {
    let global = read_f32(platform::rel(0x8081_BE94usize));
    global
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x807A1000` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801680e0_807a1000(arg3: u32) -> u32 {
    let result = call1(0x8016_80E0, arg3.wrapping_add(0x744));
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A10A0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807a10a0() -> u32 {
    let global = read_u16(platform::rel(0x8081_BE9Eusize)) as i16 as u32;
    global
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x807A10F0` (`d_basesNP`), 84 bytes.
pub unsafe fn test_state_807a10f0(this: usize) -> u32 {
    let field_6e4 = u32::from(read_u8(this + 0x6E4));
    let chosen: u32;
    if field_6e4 == 0 {
        let object_688 = read_u32(this + 0x688) as usize;
        let pointer = read_u32(0x8042_A1A0) as usize;
        let field_8 = read_u32(object_688 + 8);
        let field_22c = read_u32(pointer + 0x22C);
        let chosen_2: u32;
        if field_22c == field_8 {
            let field_18c = u32::from(read_u8(pointer + 0x18C));
            let chosen_3: u32;
            if field_18c == 0 {
                chosen_3 = 1;
            } else {
                chosen_3 = 0;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = 0;
        }
        let chosen_4: u32;
        if chosen_2 != 0 {
            chosen_4 = 1;
        } else {
            chosen_4 = 0;
        }
        chosen = chosen_4;
    } else {
        chosen = 0;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A1150` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807a1150() -> u32 {
    let global = read_u16(platform::rel(0x8081_BE9Cusize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807A1160` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_807a1160() -> u32 {
    let global = read_u16(platform::rel(0x8081_BEA0usize)) as i16 as u32;
    global
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807A1360` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807a1360() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_BE10u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807A1380` (`d_basesNP`), 48 bytes.
pub unsafe fn create_807a1380() -> u32 {
    let result = call1(0x8016_28C0, 0x260);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x807A_13B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A1430` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_807a1430(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1E8), platform::rel(0x8064_B270u32), 0x38, 2);
        call2(0x8016_9D20, arg3.wrapping_add(0x1A8), 0xFFFF_FFFF);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A1550` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_801015e0_807a1550(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1AC) as usize;
    let result = call1(0x8010_15E0, pointer as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let field_164 = u32::from(read_u8(pointer + 0x164));
    let method_2 = read_u32(object_60 + 0x60) as usize;
    call3(method_2, this as u32, result, field_164);
    call1(platform::rel(0x807A_17F0usize), this as u32);
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x1C) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807A15D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_807a15d0(this: usize) -> u32 {
    let object_1a8 = read_u32(this + 0x1A8) as usize;
    let method = read_u32(object_1a8 + 0x14) as usize;
    call1(method, (this + 0x1A8) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A1600` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a1600() -> u32 {
    1
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A1930` (`d_basesNP`), 340 bytes.
pub unsafe fn step_through_807a1a90_807a1930(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 != 0xFFFF_FFFF {
        let chosen_2: u32;
        if arg5 != 0 {
            let chosen_3: u32;
            if arg4 != 0x11 {
                if arg4 == 0xD {
                    let field_258 = u32::from(read_u8(this + 0x258));
                    let chosen_4: u32;
                    if field_258 != 0 {
                        let result = call1(platform::rel(0x807A_1A90usize), this as u32);
                        chosen_4 = result;
                    } else {
                        let object_60 = read_u32(this + 0x60) as usize;
                        let method_7 = read_u32(object_60 + 0x68) as usize;
                        let result_2 = call1(method_7, this as u32);
                        chosen_4 = result_2;
                    }
                    if arg4 == 0x11 {
                        let field_25c = read_u32(this + 0x25C);
                        if field_25c == 1 {
                            call1(platform::rel(0x807A_1A90usize), this as u32);
                            let field_25c_2 = read_u32(this + 0x25C);
                            write_u32(this + 0x25C, field_25c_2.wrapping_sub(1));
                            return field_25c_2;
                        }
                        if (field_25c as i32) > 0 {
                            write_u32(this + 0x25C, field_25c.wrapping_sub(1));
                            return field_25c;
                        }
                        let result_4 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
                        if result_4 == 0 {
                            return result_4;
                        }
                        let object_60_2 = read_u32(this + 0x60) as usize;
                        let method = read_u32(object_60_2 + 0x68) as usize;
                        let result_5 = call1(method, this as u32);
                        return result_5;
                    }
                    if arg4 == 0xD {
                        let result_6 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
                        if result_6 != 0 {
                            let object_60_3 = read_u32(this + 0x60) as usize;
                            let method_3 = read_u32(object_60_3 + 0x68) as usize;
                            let result_7 = call1(method_3, this as u32);
                            return result_7;
                        }
                        return result_6;
                    }
                    write_u8(this + 0x139, 1);
                    return chosen_4;
                }
                chosen_3 = this as u32;
            } else {
                let result_8 = call2(0x8016_2D50, 0x284, 0);
                if result_8 != 0 {
                    write_u32(this + 0x25C, 1);
                    if arg4 == 0x11 {
                        let field_25c_3 = read_u32(this + 0x25C);
                        if field_25c_3 == 1 {
                            call1(platform::rel(0x807A_1A90usize), this as u32);
                            let field_25c_4 = read_u32(this + 0x25C);
                            write_u32(this + 0x25C, field_25c_4.wrapping_sub(1));
                            return field_25c_4;
                        }
                        if (field_25c_3 as i32) > 0 {
                            write_u32(this + 0x25C, field_25c_3.wrapping_sub(1));
                            return field_25c_3;
                        }
                        let result_10 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
                        if result_10 == 0 {
                            return result_10;
                        }
                        let object_60_4 = read_u32(this + 0x60) as usize;
                        let method_4 = read_u32(object_60_4 + 0x68) as usize;
                        let result_11 = call1(method_4, this as u32);
                        return result_11;
                    }
                    if arg4 == 0xD {
                        let result_12 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
                        if result_12 != 0 {
                            let object_60_5 = read_u32(this + 0x60) as usize;
                            let method_6 = read_u32(object_60_5 + 0x68) as usize;
                            let result_13 = call1(method_6, this as u32);
                            return result_13;
                        }
                        return result_12;
                    }
                    write_u8(this + 0x139, 1);
                    return result_8;
                }
                write_u32(this + 0x25C, 0x3C);
                chosen_3 = result_8;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        if arg4 == 0x11 {
            let field_25c_5 = read_u32(this + 0x25C);
            if field_25c_5 == 1 {
                call1(platform::rel(0x807A_1A90usize), this as u32);
                let field_25c_6 = read_u32(this + 0x25C);
                write_u32(this + 0x25C, field_25c_6.wrapping_sub(1));
                return field_25c_6;
            }
            if (field_25c_5 as i32) > 0 {
                write_u32(this + 0x25C, field_25c_5.wrapping_sub(1));
                return field_25c_5;
            }
            let result_15 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
            if result_15 == 0 {
                return result_15;
            }
            let object_60_6 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_6 + 0x68) as usize;
            let result_16 = call1(method_2, this as u32);
            return result_16;
        }
        if arg4 == 0xD {
            let result_17 = call2(platform::rel(0x807A_1B30usize), this as u32, arg4);
            if result_17 != 0 {
                let object_60_7 = read_u32(this + 0x60) as usize;
                let method_5 = read_u32(object_60_7 + 0x68) as usize;
                let result_18 = call1(method_5, this as u32);
                return result_18;
            }
            return result_17;
        }
        write_u8(this + 0x139, 1);
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls `0x80600160`.
///
/// # Original (untabled)
/// - Address: `0x807A1C50` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80600160_807a1c50() -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807D_02F0usize));
    let global_2 = read_f32(platform::rel(0x807D_02F4usize));
    let global_3 = read_f32(platform::rel(0x807D_02F8usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x8081_C0FCusize), global_4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_3);
    write_f32(platform::rel(0x8081_C108usize), global);
    write_f32(platform::rel(0x8081_C10Cusize), global_2);
    write_f32(platform::rel(0x8081_C110usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x807A_1CE0u32), platform::rel(0x8083_2F00u32), platform::rel(0x8081_C0F0u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8083_2F0Cusize), global_5);
    platform::rel(0x8083_0000u32)
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807A1CE0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807a1ce0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8081_C0F0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807A1D00` (`d_basesNP`), 388 bytes.
pub unsafe fn create_807a1d00() -> u32 {
    let result = call1(0x8016_28C0, 0xA90);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_C2D0u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8081_C2D0u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_8D10, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x430) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x468) as usize, 0);
        write_u32(result.wrapping_add(0x46C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x470) as usize, 0);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x478), 0x8032_95D8);
        write_u32(result.wrapping_add(0x46C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x494) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x4C4));
        write_u32(result.wrapping_add(0x4C4) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x5D8) as usize, 0);
        write_u32(result.wrapping_add(0x5DC) as usize, 0);
        write_u8(result.wrapping_add(0x5E0) as usize, 0);
        write_u8(result.wrapping_add(0x5E1) as usize, 0);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x5EC));
        write_u32(result.wrapping_add(0x5EC) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x700) as usize, 0);
        write_u32(result.wrapping_add(0x704) as usize, 0);
        write_u8(result.wrapping_add(0x708) as usize, 0);
        write_u8(result.wrapping_add(0x709) as usize, 0);
        write_u32(result.wrapping_add(0x70C) as usize, 0);
        write_u32(result.wrapping_add(0x710) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x714));
        write_u32(result.wrapping_add(0x714) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x828) as usize, 0);
        write_u32(result.wrapping_add(0x82C) as usize, 0);
        write_u8(result.wrapping_add(0x830) as usize, 0);
        write_u8(result.wrapping_add(0x831) as usize, 0);
        write_u32(result.wrapping_add(0x834) as usize, 0);
        write_u32(result.wrapping_add(0x838) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x83C));
        write_u32(result.wrapping_add(0x83C) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x950) as usize, 0);
        write_u32(result.wrapping_add(0x954) as usize, 0);
        write_u8(result.wrapping_add(0x958) as usize, 0);
        write_u8(result.wrapping_add(0x959) as usize, 0);
        write_u32(result.wrapping_add(0x95C) as usize, 0);
        write_u32(result.wrapping_add(0x960) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x964));
        write_u32(result.wrapping_add(0x964) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0xA78) as usize, 0);
        write_u32(result.wrapping_add(0xA7C) as usize, 0);
        write_u8(result.wrapping_add(0xA80) as usize, 0);
        write_u8(result.wrapping_add(0xA81) as usize, 0);
        write_u32(result.wrapping_add(0xA84) as usize, 0);
        write_u32(result.wrapping_add(0xA88) as usize, 0);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A1E90` (`d_basesNP`), 304 bytes.
pub unsafe fn step_through_807a1fc0_807a1e90(this: usize) -> u32 {
    call1(platform::rel(0x807A_1FC0usize), this as u32);
    let global = read_f32(platform::rel(0x807D_0380usize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807D_037Cusize));
    let global_3 = read_f32(platform::rel(0x807D_0384usize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0x4C0, global);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global)));
    write_f32(this + 0xB4, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807D_0358u32), fadds(f64::from(field_b0), f64::from(global)), global, global_2);
    call1(0x8008_C330, (this + 0x148) as u32);
    let global_4 = read_f32(platform::rel(0x807D_0388usize));
    let global_5 = read_f32(0x8042_BB08);
    let global_6 = read_f32(platform::rel(0x807D_038Cusize));
    let global_7 = read_f32(0x8042_BB0C);
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    write_f32(this + 0x328, global_5);
    write_f32(this + 0x32C, global_7);
    let method_call = platform::guest_fn!(0x8016_7B60, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x46C) as u32, 0, 0, global_5, global_6, global_4);
    let global_8 = read_f32(platform::rel(0x807D_037Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3F0) as u32, (this + 0x46C) as u32, global_8);
    let field_4 = read_u32(this + 4);
    let global_9 = read_f32(platform::rel(0x807D_0388usize));
    write_f32(this + 0x4A0, global_9);
    if field_4 & 1 == 1 {
        let global_10 = read_f32(platform::rel(0x807D_0390usize));
        write_f32(this + 0xE0, global_10);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8083_3020u32));
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8083_2F20u32));
    }
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A20B0` (`d_basesNP`), 336 bytes.
pub unsafe fn step_through_807a2320_807a20b0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x10) as usize;
    call1(method_4, (this + 0x394) as u32);
    let object_46c = read_u32(this + 0x46C) as usize;
    let method_5 = read_u32(object_46c + 0x14) as usize;
    call1(method_5, (this + 0x46C) as u32);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let global = read_f32(platform::rel(0x807D_0394usize));
    let field_b0 = read_f32(this + 0xB0);
    write_u16(this + 0x102, field_102.wrapping_add(0x200) as u16);
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x807D_0398usize));
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fadds(f64::from(global), f64::from(field_b0)));
    write_f32(stack + 0x14, global_2);
    let object_714 = read_u32(this + 0x714) as usize;
    let method_2 = read_u32(object_714 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x714) as u32, platform::rel(0x8081_C658u32), 0, (stack + 0xC) as u32, 0, 0, fadds(f64::from(global), f64::from(field_b0)), field_ac);
    let object_83c = read_u32(this + 0x83C) as usize;
    let method_3 = read_u32(object_83c + 0xA0) as usize;
    call6(method_3, (this + 0x83C) as u32, platform::rel(0x8081_C644u32), 0, (stack + 0xC) as u32, 0, 0);
    let global_3 = read_f32(platform::rel(0x807D_0394usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac_2 = read_f32(this + 0xAC);
    let global_4 = read_f32(platform::rel(0x807D_0398usize));
    write_f32(stack, field_ac_2);
    write_f32(stack + 4, fadds(f64::from(global_3), f64::from(field_b0_2)));
    write_f32(stack + 8, global_4);
    let object_964 = read_u32(this + 0x964) as usize;
    let method = read_u32(object_964 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x964) as u32, platform::rel(0x8081_C66Cu32), 0, stack as u32, 0, 0, fadds(f64::from(global_3), f64::from(field_b0_2)), field_ac_2);
    call1(platform::rel(0x807A_2320usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A2230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a2230() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A2240` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a2240() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A2250` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_801662f0_807a2250(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let field_4 = read_u32(this + 4);
        let method_2 = read_u32(object_60 + 0x3F4) as usize;
        let result = call3(method_2, object_4 as u32, field_4, 8);
        chosen = result;
    } else {
        let chosen_2: u32;
        if field_38c == 3 {
            let field_8 = u32::from(read_u16(object_4 + 8));
            let chosen_3: u32;
            if field_8.wrapping_add(0xFF7B) & 0xFFFF <= 1 {
                let field_5ec = read_u32(object_4 + 0x5EC);
                let chosen_4: u32;
                if (field_5ec as i32) < 0 {
                    let global = read_u32(platform::rel(0x80B2_B878usize));
                    write_u32(object_4 + 0x5EC, global);
                    let global_2 = read_f32(platform::rel(0x807D_0388usize));
                    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                    method_call((object_4 + 0x5C0) as u32, 0, global_2);
                    let object_60_2 = read_u32(object_4 + 0x60) as usize;
                    let method = read_u32(object_60_2 + 0xD4) as usize;
                    let result_3 = call2(method, object_4 as u32, platform::rel(0x80B6_FB68u32));
                    chosen_4 = result_3;
                } else {
                    chosen_4 = field_8.wrapping_add(0x0001_0000);
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = field_8.wrapping_add(0x0001_0000);
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = field_38c;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x807A2590` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_807a2590(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x807A2690` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_807a2690(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A27C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a27c0() {
}

/// Stores 6 fields, starting at `+0x4BC`.
///
/// # Original (untabled)
/// - Address: `0x807A2850` (`d_basesNP`), 76 bytes.
pub unsafe fn copy_into_4bc_807a2850(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    if (field_4 >> 8) & 7 == 0 {
        write_u32(this + 0x4BC, 3);
    } else {
        write_u32(this + 0x4BC, (field_4 >> 8) & 7);
    }
    let global = read_f32(platform::rel(0x807D_0388usize));
    let global_2 = read_f32(platform::rel(0x807D_0304usize));
    write_u32(this + 0x49C, 0xB4);
    write_f32(this + 0x4A4, global_2);
    write_f32(this + 0x4A8, global);
    write_u32(this + 0x360, 1);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A28A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a28a0() {
}

/// Stores 4 fields, starting at `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x807A2A70` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_4a4_807a2a70(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807D_0308usize));
    let global_2 = read_f32(platform::rel(0x807D_03B0usize));
    let global_3 = read_f32(platform::rel(0x807D_030Cusize));
    write_f32(this + 0x4A4, global_3);
    write_f32(this + 0x4A8, global);
    write_f32(this + 0x4A0, (f64::from(global_2) * f64::from(global)) as f32);
    write_u32(this + 0x360, 1);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A2AB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a2ab0() {
}

/// Stores 5 fields, starting at `+0x4BC`.
///
/// # Original (untabled)
/// - Address: `0x807A2C50` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_4bc_807a2c50(this: usize) {
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 7 == 0 {
        write_u32(this + 0x4BC, 3);
    } else {
        write_u32(this + 0x4BC, (field_4 >> 4) & 7);
    }
    let global = read_f32(platform::rel(0x807D_0388usize));
    write_u32(this + 0x49C, 0xF0);
    write_f32(this + 0x4A8, global);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A2C90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a2c90() {
}

/// Stores 3 fields, starting at `+0x4A0`.
///
/// # Original (untabled)
/// - Address: `0x807A2EA0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_4a0_807a2ea0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807D_0388usize));
    let global_2 = read_f32(platform::rel(0x807D_0310usize));
    let global_3 = read_f32(platform::rel(0x807D_0314usize));
    write_f32(this + 0x4A0, global);
    write_f32(this + 0x4A4, global_3);
    write_f32(this + 0x4A8, -global_2);
    global_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A2ED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a2ed0() {
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A3000` (`d_basesNP`), 392 bytes.
pub unsafe fn step_through_8016d4b0_807a3000(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x964) as u32) != 0 {
            write_u32(this + 0x964, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x964) as u32, 0x8032_9958);
            if ((this + 0x964) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x964) as u32, 0);
            }
        }
        if ((this + 0x83C) as u32) != 0 {
            write_u32(this + 0x83C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x83C) as u32, 0x8032_9958);
            if ((this + 0x83C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x83C) as u32, 0);
            }
        }
        if ((this + 0x714) as u32) != 0 {
            write_u32(this + 0x714, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x714) as u32, 0x8032_9958);
            if ((this + 0x714) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x714) as u32, 0);
            }
        }
        if ((this + 0x5EC) as u32) != 0 {
            write_u32(this + 0x5EC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5EC) as u32, 0x8032_9958);
            if ((this + 0x5EC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5EC) as u32, 0);
            }
        }
        if ((this + 0x4C4) as u32) != 0 {
            write_u32(this + 0x4C4, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x4C4) as u32, 0x8032_9958);
            if ((this + 0x4C4) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x4C4) as u32, 0);
            }
        }
        call2(0x8016_76A0, (this + 0x46C) as u32, 0xFFFF_FFFF);
        if ((this + 0x430) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x430) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A3190` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_807a3190() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_C3C8usize));
    let global_2 = read_u32(platform::rel(0x8081_C3CCusize));
    let global_3 = read_u32(platform::rel(0x8081_C3D0usize));
    let global_4 = read_u32(platform::rel(0x8081_C3D4usize));
    let global_5 = read_u32(platform::rel(0x8081_C3D8usize));
    let global_6 = read_u32(platform::rel(0x8081_C3DCusize));
    let global_7 = read_u32(platform::rel(0x8081_C3E0usize));
    let global_8 = read_u32(platform::rel(0x8081_C3E4usize));
    let global_9 = read_u32(platform::rel(0x8081_C3E8usize));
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
    method_call(platform::rel(0x8083_2F20u32), platform::rel(0x8081_C4C4u32), platform::rel(0x8081_C3E0u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8083_2F20usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_2F2Cusize), local_f8);
    write_u32(platform::rel(0x8083_2F30usize), local_fc);
    write_u32(platform::rel(0x8083_2F34usize), local_100);
    write_u32(platform::rel(0x8083_2F38usize), local_ec);
    write_u32(platform::rel(0x8083_2F3Cusize), local_f0);
    write_u32(platform::rel(0x8083_2F40usize), local_f4);
    write_u32(platform::rel(0x8083_2F44usize), local_e0);
    write_u32(platform::rel(0x8083_2F48usize), local_e4);
    write_u32(platform::rel(0x8083_2F4Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_2F20u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_2F10u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x8081_C3ECusize));
    let global_11 = read_u32(platform::rel(0x8081_C3F0usize));
    let global_12 = read_u32(platform::rel(0x8081_C3F4usize));
    let global_13 = read_u32(platform::rel(0x8081_C3F8usize));
    let global_14 = read_u32(platform::rel(0x8081_C3FCusize));
    let global_15 = read_u32(platform::rel(0x8081_C400usize));
    let global_16 = read_u32(platform::rel(0x8081_C404usize));
    let global_17 = read_u32(platform::rel(0x8081_C408usize));
    let global_18 = read_u32(platform::rel(0x8081_C40Cusize));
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
    method_call(platform::rel(0x8083_2F60u32), platform::rel(0x8081_C4ECu32), platform::rel(0x8081_C404u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8083_2F60usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_2F6Cusize), local_d4);
    write_u32(platform::rel(0x8083_2F70usize), local_d8);
    write_u32(platform::rel(0x8083_2F74usize), local_dc);
    write_u32(platform::rel(0x8083_2F78usize), local_c8);
    write_u32(platform::rel(0x8083_2F7Cusize), local_cc);
    write_u32(platform::rel(0x8083_2F80usize), local_d0);
    write_u32(platform::rel(0x8083_2F84usize), local_bc);
    write_u32(platform::rel(0x8083_2F88usize), local_c0);
    write_u32(platform::rel(0x8083_2F8Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_2F60u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_2F50u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x8081_C410usize));
    let global_20 = read_u32(platform::rel(0x8081_C414usize));
    let global_21 = read_u32(platform::rel(0x8081_C418usize));
    let global_22 = read_u32(platform::rel(0x8081_C41Cusize));
    let global_23 = read_u32(platform::rel(0x8081_C420usize));
    let global_24 = read_u32(platform::rel(0x8081_C424usize));
    let global_25 = read_u32(platform::rel(0x8081_C428usize));
    let global_26 = read_u32(platform::rel(0x8081_C42Cusize));
    let global_27 = read_u32(platform::rel(0x8081_C430usize));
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
    method_call(platform::rel(0x8083_2FA0u32), platform::rel(0x8081_C510u32), platform::rel(0x8081_C428u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8083_2FA0usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_2FACusize), local_b0);
    write_u32(platform::rel(0x8083_2FB0usize), local_b4);
    write_u32(platform::rel(0x8083_2FB4usize), local_b8);
    write_u32(platform::rel(0x8083_2FB8usize), local_a4);
    write_u32(platform::rel(0x8083_2FBCusize), local_a8);
    write_u32(platform::rel(0x8083_2FC0usize), local_ac);
    write_u32(platform::rel(0x8083_2FC4usize), local_98);
    write_u32(platform::rel(0x8083_2FC8usize), local_9c);
    write_u32(platform::rel(0x8083_2FCCusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_2FA0u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_2F90u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x8081_C434usize));
    let global_29 = read_u32(platform::rel(0x8081_C438usize));
    let global_30 = read_u32(platform::rel(0x8081_C43Cusize));
    let global_31 = read_u32(platform::rel(0x8081_C440usize));
    let global_32 = read_u32(platform::rel(0x8081_C444usize));
    let global_33 = read_u32(platform::rel(0x8081_C448usize));
    let global_34 = read_u32(platform::rel(0x8081_C44Cusize));
    let global_35 = read_u32(platform::rel(0x8081_C450usize));
    let global_36 = read_u32(platform::rel(0x8081_C454usize));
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
    method_call(platform::rel(0x8083_2FE0u32), platform::rel(0x8081_C53Cu32), platform::rel(0x8081_C44Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_2FE0usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_2FECusize), local_8c);
    write_u32(platform::rel(0x8083_2FF0usize), local_90);
    write_u32(platform::rel(0x8083_2FF4usize), local_94);
    write_u32(platform::rel(0x8083_2FF8usize), local_80);
    write_u32(platform::rel(0x8083_2FFCusize), local_84);
    write_u32(platform::rel(0x8083_3000usize), local_88);
    write_u32(platform::rel(0x8083_3004usize), local_74);
    write_u32(platform::rel(0x8083_3008usize), local_78);
    write_u32(platform::rel(0x8083_300Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_2FE0u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_2FD0u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x8081_C458usize));
    let global_38 = read_u32(platform::rel(0x8081_C45Cusize));
    let global_39 = read_u32(platform::rel(0x8081_C460usize));
    let global_40 = read_u32(platform::rel(0x8081_C464usize));
    let global_41 = read_u32(platform::rel(0x8081_C468usize));
    let global_42 = read_u32(platform::rel(0x8081_C46Cusize));
    let global_43 = read_u32(platform::rel(0x8081_C470usize));
    let global_44 = read_u32(platform::rel(0x8081_C474usize));
    let global_45 = read_u32(platform::rel(0x8081_C478usize));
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
    method_call(platform::rel(0x8083_3020u32), platform::rel(0x8081_C568u32), platform::rel(0x8081_C470u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_3020usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_302Cusize), local_68);
    write_u32(platform::rel(0x8083_3030usize), local_6c);
    write_u32(platform::rel(0x8083_3034usize), local_70);
    write_u32(platform::rel(0x8083_3038usize), local_5c);
    write_u32(platform::rel(0x8083_303Cusize), local_60);
    write_u32(platform::rel(0x8083_3040usize), local_64);
    write_u32(platform::rel(0x8083_3044usize), local_50);
    write_u32(platform::rel(0x8083_3048usize), local_54);
    write_u32(platform::rel(0x8083_304Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_3020u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_3010u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x8081_C47Cusize));
    let global_47 = read_u32(platform::rel(0x8081_C480usize));
    let global_48 = read_u32(platform::rel(0x8081_C484usize));
    let global_49 = read_u32(platform::rel(0x8081_C488usize));
    let global_50 = read_u32(platform::rel(0x8081_C48Cusize));
    let global_51 = read_u32(platform::rel(0x8081_C490usize));
    let global_52 = read_u32(platform::rel(0x8081_C494usize));
    let global_53 = read_u32(platform::rel(0x8081_C498usize));
    let global_54 = read_u32(platform::rel(0x8081_C49Cusize));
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
    method_call(platform::rel(0x8083_3060u32), platform::rel(0x8081_C594u32), platform::rel(0x8081_C494u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_3060usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_306Cusize), local_44);
    write_u32(platform::rel(0x8083_3070usize), local_48);
    write_u32(platform::rel(0x8083_3074usize), local_4c);
    write_u32(platform::rel(0x8083_3078usize), local_38);
    write_u32(platform::rel(0x8083_307Cusize), local_3c);
    write_u32(platform::rel(0x8083_3080usize), local_40);
    write_u32(platform::rel(0x8083_3084usize), local_2c);
    write_u32(platform::rel(0x8083_3088usize), local_30);
    write_u32(platform::rel(0x8083_308Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_3060u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_3050u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x8081_C4A0usize));
    let global_56 = read_u32(platform::rel(0x8081_C4A4usize));
    let global_57 = read_u32(platform::rel(0x8081_C4A8usize));
    let global_58 = read_u32(platform::rel(0x8081_C4ACusize));
    let global_59 = read_u32(platform::rel(0x8081_C4B0usize));
    let global_60 = read_u32(platform::rel(0x8081_C4B4usize));
    let global_61 = read_u32(platform::rel(0x8081_C4B8usize));
    let global_62 = read_u32(platform::rel(0x8081_C4BCusize));
    let global_63 = read_u32(platform::rel(0x8081_C4C0usize));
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
    method_call(platform::rel(0x8083_30A0u32), platform::rel(0x8081_C5BCu32), platform::rel(0x8081_C4B8u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_30A0usize), platform::rel(0x8081_C5E8u32));
    write_u32(platform::rel(0x8083_30ACusize), local_20);
    write_u32(platform::rel(0x8083_30B0usize), local_24);
    write_u32(platform::rel(0x8083_30B4usize), local_28);
    write_u32(platform::rel(0x8083_30B8usize), local_14);
    write_u32(platform::rel(0x8083_30BCusize), local_18);
    write_u32(platform::rel(0x8083_30C0usize), local_1c);
    write_u32(platform::rel(0x8083_30C4usize), global_55);
    write_u32(platform::rel(0x8083_30C8usize), local_c);
    write_u32(platform::rel(0x8083_30CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8083_30A0u32), platform::rel(0x807A_3700u32), platform::rel(0x8083_3090u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A3760` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807a3760(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807A37F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807a37f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A3940` (`d_basesNP`), 540 bytes.
pub unsafe fn step_through_807a3d00_807a3940(this: usize) -> u32 {
    let field_38f = u32::from(read_u8(this + 0x38F));
    if field_38f == 1 {
        let global = read_f32(platform::rel(0x807D_0410usize));
        write_f32(this + 0xB4, global);
    } else {
        let global_2 = read_f32(platform::rel(0x807D_0414usize));
        write_f32(this + 0xB4, global_2);
    }
    let field_4 = read_u32(this + 4);
    let global_3 = read_f32(platform::rel(0x807D_0418usize));
    let global_4 = read_f32(platform::rel(0x807D_041Cusize));
    let global_5 = read_f32(platform::rel(0x807D_0404usize));
    let global_6 = read_f32(platform::rel(0x807D_0400usize));
    let global_7 = read_f32(platform::rel(0x807D_040Cusize));
    let global_8 = read_f32(platform::rel(0x807D_0408usize));
    let global_9 = read_f32(platform::rel(0x807D_0420usize));
    let global_10 = read_f32(platform::rel(0x807D_0424usize));
    let global_11 = read_f32(platform::rel(0x807D_0428usize));
    write_u32(this + 0x5F8, field_4 & 0xF);
    write_u32(this + 0x5FC, (field_4 >> 12) & 0xF);
    write_u32(this + 0x5F0, (field_4 >> 24) & 0xF);
    write_u32(this + 0x5F4, (field_4 >> 28) & 7);
    write_u32(this + 0x608, (field_4 >> 16) & 0xF);
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_3);
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_7);
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xF4, global_9);
    write_f32(this + 0xF8, global_10);
    write_f32(this + 0xFC, global_3);
    write_f32(this + 0x114, global_11);
    let method_call = platform::guest_fn!(platform::rel(0x807A_3D00usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, (field_4 >> 16) & 0xF, (field_4 >> 28) & 7, (field_4 >> 24) & 0xF, (field_4 >> 12) & 0xF, field_4 & 0xF, global_10, global_9, global_4, global_3, global_7, global_8, global_5, global_6);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807D_03D4u32), platform::rel(0x807D_03E0u32), platform::rel(0x807D_03F0u32));
    let field_5fc = read_u32(this + 0x5FC);
    let global_12 = read_f32(platform::rel(0x807D_0420usize));
    write_f32(this + 0xDC, global_12);
    write_f32(this + 0xE0, global_12);
    write_f32(this + 0xE4, global_12);
    if field_5fc != 1 {
        let field_38f_2 = u32::from(read_u8(this + 0x38F));
        if field_38f_2 != 1 {
            let global_13 = read_f32(platform::rel(0x807D_042Cusize));
            write_f32(this + 0xB4, global_13);
        }
        write_u32(this + 0x600, 8);
        if (field_4 >> 4) & 0xFF == 3 {
            let field_5f0 = read_u32(this + 0x5F0);
            if field_5f0 == 1 {
                write_u8(this + 0x348, (field_4 >> 31) as u8);
                let object_60 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60 + 0xD4) as usize;
                call2(method_3, this as u32, platform::rel(0x8083_31A0u32));
                return 1;
            }
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_2 + 0xD4) as usize;
            call2(method_4, this as u32, platform::rel(0x8083_3120u32));
            return 1;
        }
        let field_5f0_2 = read_u32(this + 0x5F0);
        if field_5f0_2 == 1 {
            write_u8(this + 0x348, (field_4 >> 31) as u8);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_3 + 0xD4) as usize;
            call2(method, this as u32, platform::rel(0x8083_3160u32));
            return 1;
        }
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_4 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x8083_30E0u32));
    } else {
        let field_120 = read_u32(this + 0x120);
        write_u32(this + 0x120, field_120 | 0x10);
        call2(platform::rel(0x807A_4070usize), this as u32, (field_4 >> 20) & 0xF);
        write_u8(this + 0x348, ((field_4 >> 4) & 0xFF) as u8);
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_5 + 0xD4) as usize;
        call2(method_5, this as u32, platform::rel(0x8083_31E0u32));
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807A3B60` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_807a3c00_807a3b60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x807A_3C00usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807A3BC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_807a3bc0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807A3BF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807a3bf0() -> u32 {
    1
}

/// Calls `0x807A3EC0`.
///
/// # Original (untabled)
/// - Address: `0x807A4280` (`d_basesNP`), 24 bytes.
pub unsafe fn call_807a3ec0_807a4280(this: usize) -> u32 {
    write_u8(this + 0x60E, 1);
    write_u16(this + 0x60C, 0xD);
    let result = call2(platform::rel(0x807A_3EC0usize), this as u32, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A42A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a42a0() {
}

/// Calls `0x807A3EC0`.
///
/// # Original (untabled)
/// - Address: `0x807A4330` (`d_basesNP`), 24 bytes.
pub unsafe fn call_807a3ec0_807a4330(this: usize) -> u32 {
    write_u8(this + 0x60E, 1);
    write_u16(this + 0x60C, 0xD);
    let result = call2(platform::rel(0x807A_3EC0usize), this as u32, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4350` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a4350() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4530` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_807a4530() {
}

/// Calls `0x807A4360`.
///
/// # Original (untabled)
/// - Address: `0x807A4540` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807a4360_807a4540(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x807A_4360usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4610` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_807a4610() {
}

/// Calls `0x807A4360`.
///
/// # Original (untabled)
/// - Address: `0x807A4620` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807a4360_807a4620(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x807A_4360usize), arg3);
    result
}

/// Calls `0x807A3EC0`.
///
/// # Original (untabled)
/// - Address: `0x807A4630` (`d_basesNP`), 60 bytes.
pub unsafe fn call_807a3ec0_807a4630(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f82fb40 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807D_04C0u32))) as usize);
    let global = read_f32(platform::rel(0x807D_04C8usize));
    write_u8(this + 0x60E, 1);
    write_f32(this + 0xE8, field_7f82fb40);
    write_f32(this + 0xEC, global);
    write_u8(this + 0x60F, 0);
    let method_call = platform::guest_fn!(platform::rel(0x807A_3EC0usize), fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call(this as u32, 1, platform::rel(0x807D_04C0u32), 1, field_7f82fb40);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4670` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a4670() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4790` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a4790() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x807A4880` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_807a4880() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807A4890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807a4890() {
}
