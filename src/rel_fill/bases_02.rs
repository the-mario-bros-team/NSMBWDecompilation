//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, read_u16, read_u32, read_u8, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8062EF00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8062ef00(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8062EF10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8062ef10(this: usize) -> u32 {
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
/// - Address: `0x8062EF30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8062ef30(this: usize) -> u32 {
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
/// - Address: `0x8062EF50` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8062ef50(this: usize) -> u32 {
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
/// - Address: `0x8062EF70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8062ef70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8062EF80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8062ef80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8062EF90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8062ef90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8062EFA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8062efa0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8062EFB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8062efb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8062EFC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8062efc0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062FE30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8062fe30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8062FEC0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8062fec0() -> u32 {
    let result = call1(0x8016_28C0, 0x2B4);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_FEF0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8062FFB0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8062ffb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80630100` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80630100(arg3: u32, arg4: u32) {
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
/// - Address: `0x80630440` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80630440(arg3: u32) -> u32 {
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

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80630480` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80630de0_80630480(this: usize) -> u32 {
    let field_290 = u32::from(read_u8(this + 0x290));
    if field_290 != 0 {
        let field_291 = u32::from(read_u8(this + 0x291));
        if field_291 != 0 {
            call1(platform::rel(0x8063_0DE0usize), this as u32);
            let object_208 = read_u32(this + 0x208) as usize;
            let method = read_u32(object_208 + 0x10) as usize;
            call1(method, (this + 0x208) as u32);
            call1(platform::rel(0x8063_0820usize), this as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method_2 = read_u32(object_78 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80630500` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80630500(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80630510` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80630510(this: usize) -> u32 {
    let field_290 = u32::from(read_u8(this + 0x290));
    if field_290 != 0 {
        let field_291 = u32::from(read_u8(this + 0x291));
        if field_291 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80630550` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80630550(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80630F90` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_80630f90(this: usize) -> u32 {
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_6448u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80630FB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80630fb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x294`.
///
/// # Original (untabled)
/// - Address: `0x80630FC0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_294_80630fc0(this: usize) {
    write_u8(this + 0x294, 0);
    write_u8(this + 0x293, 0);
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x80630FD0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_28c_80630fd0(this: usize) {
    write_u32(this + 0x28C, 0);
    write_u32(this + 0x2A4, 0);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80630FE0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_virtual_80630fe0(this: usize) -> u32 {
    let field_28c = read_u32(this + 0x28C);
    if field_28c.wrapping_sub(4) > 1 {
        if field_28c != 1 {
            if field_28c == 2 {
                let object_208 = read_u32(this + 0x208) as usize;
                let method = read_u32(object_208 + 0x18) as usize;
                let result = call3(method, (this + 0x208) as u32, platform::rel(0x8082_64C8u32), field_28c);
                return result;
            }
            if field_28c == 3 {
                write_u8(this + 0x294, 0);
                let object_208_2 = read_u32(this + 0x208) as usize;
                let method_2 = read_u32(object_208_2 + 0x18) as usize;
                let result_2 = call3(method_2, (this + 0x208) as u32, platform::rel(0x8082_6548u32), field_28c);
                return result_2;
            }
            if field_28c == 6 {
                let object_208_3 = read_u32(this + 0x208) as usize;
                let method_3 = read_u32(object_208_3 + 0x18) as usize;
                let result_3 = call3(method_3, (this + 0x208) as u32, platform::rel(0x8082_6588u32), field_28c);
                return result_3;
            }
            return this as u32;
        }
        write_u8(this + 0x294, 1);
        let object_208_4 = read_u32(this + 0x208) as usize;
        let method_4 = read_u32(object_208_4 + 0x18) as usize;
        let result_4 = call3(method_4, (this + 0x208) as u32, platform::rel(0x8082_6488u32), field_28c);
        return result_4;
    }
    let object_208_5 = read_u32(this + 0x208) as usize;
    let method_5 = read_u32(object_208_5 + 0x18) as usize;
    let result_5 = call3(method_5, (this + 0x208) as u32, platform::rel(0x8082_6508u32), field_28c);
    result_5
}

/// Writes fixed values, starting at `+0x293`.
///
/// # Original (untabled)
/// - Address: `0x80631280` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_293_80631280(this: usize) {
    write_u8(this + 0x293, 0);
}

/// Writes fixed values, starting at `+0x293`.
///
/// # Original (untabled)
/// - Address: `0x80631290` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_293_80631290(this: usize) {
    write_u8(this + 0x293, 1);
}

/// Writes fixed values, starting at `+0x293`.
///
/// # Original (untabled)
/// - Address: `0x80631400` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_293_80631400(this: usize) {
    write_u8(this + 0x293, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80631780` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80631780(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80631790` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80631790(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806317A0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806317a0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80631800` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80631800(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80631810` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80631810(this: usize) -> u32 {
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
/// - Address: `0x80631830` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80631830(this: usize) -> u32 {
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
/// - Address: `0x80631850` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80631850(this: usize) -> u32 {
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
/// - Address: `0x80631870` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80631870(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80631880` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80631880(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80631890` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80631890(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806318A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806318a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806318B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806318b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806318C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806318c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80631F20` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80631f20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80631FB0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80631fb0() -> u32 {
    let result = call1(0x8016_28C0, 0x710);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_1FE0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80632250` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_8015f9f0_80632250(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x59C) != 0 {
            if arg3.wrapping_add(0x59C) != 0 {
                if arg3.wrapping_add(0x5B4) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x5B4), 0);
                }
            }
        }
        call2(0x800C_89A0, arg3.wrapping_add(0x404), 0xFFFF_FFFF);
        call2(0x8000_6AF0, arg3.wrapping_add(0x330), 0xFFFF_FFFF);
        call2(0x8000_6AF0, arg3.wrapping_add(0x25C), 0xFFFF_FFFF);
        call2(0x8000_6AF0, arg3.wrapping_add(0x188), 0xFFFF_FFFF);
        call2(0x8000_6AF0, arg3.wrapping_add(0xB4), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806327C0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_806327c0(arg3: u32) -> u32 {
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

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80632820` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_800c9560_80632820(this: usize) -> u32 {
    let field_67f = u32::from(read_u8(this + 0x67F));
    if field_67f == 0 {
        let field_67e = u32::from(read_u8(this + 0x67E));
        if field_67e != 0 {
            let field_67c = u32::from(read_u8(this + 0x67C));
            if field_67c != 0 {
                let object_59c = read_u32(this + 0x59C) as usize;
                let method = read_u32(object_59c + 0x10) as usize;
                call1(method, (this + 0x59C) as u32);
                call1(0x800C_9560, (this + 0x404) as u32);
                call1(platform::rel(0x8063_31F0usize), this as u32);
                call1(platform::rel(0x8063_29E0usize), this as u32);
                let object_40c = read_u32(this + 0x40C) as usize;
                let method_2 = read_u32(object_40c + 0x10) as usize;
                call1(method_2, (this + 0x404) as u32);
                let field_687 = u32::from(read_u8(this + 0x687));
                if field_687 != 0 {
                    call1(platform::rel(0x8063_2DC0usize), this as u32);
                }
                call1(platform::rel(0x8063_2AF0usize), this as u32);
                return 1;
            }
        }
        return 1;
    }
    let object_40c_2 = read_u32(this + 0x40C) as usize;
    let method_3 = read_u32(object_40c_2 + 0x10) as usize;
    call1(method_3, (this + 0x404) as u32);
    call1(platform::rel(0x8063_29E0usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80632900` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80632900(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80632910` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80632910(this: usize) -> u32 {
    let field_67e = u32::from(read_u8(this + 0x67E));
    if field_67e != 0 {
        let field_67c = u32::from(read_u8(this + 0x67C));
        if field_67c != 0 {
            call1(0x8000_6EA0, (this + 0x404) as u32);
        }
    }
    1
}

/// Writes fixed values, starting at `+0x687`.
///
/// # Original (untabled)
/// - Address: `0x80633720` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_687_80633720(this: usize) {
    write_u8(this + 0x687, 0);
    write_u8(this + 0x689, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80633AE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80633ae0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x54`.
///
/// # Original (untabled)
/// - Address: `0x80633AF0` (`d_basesNP`), 48 bytes.
pub unsafe fn reset_54_80633af0() -> u32 {
    let pointer = read_u32(0x8042_A028) as usize;
    let object_4 = read_u32(pointer + 4) as usize;
    write_u8(object_4 + 0x54, 1);
    let object_8 = read_u32(pointer + 8) as usize;
    write_u8(object_8 + 0x54, 1);
    let object_c = read_u32(pointer + 0xC) as usize;
    write_u8(object_c + 0x54, 1);
    let object_10 = read_u32(pointer + 0x10) as usize;
    write_u8(object_10 + 0x54, 1);
    object_10 as u32
}

/// Writes fixed values, starting at `+0x687`.
///
/// # Original (untabled)
/// - Address: `0x80633CC0` (`d_basesNP`), 44 bytes.
pub unsafe fn reset_687_80633cc0(this: usize) -> u32 {
    let object_64c = read_u32(this + 0x64C) as usize;
    write_u8(this + 0x687, 0);
    write_u8(object_64c + 0x267, 0);
    let object_650 = read_u32(this + 0x650) as usize;
    write_u8(object_650 + 0x267, 0);
    let object_654 = read_u32(this + 0x654) as usize;
    write_u8(object_654 + 0x267, 0);
    let object_658 = read_u32(this + 0x658) as usize;
    write_u8(object_658 + 0x267, 0);
    object_658 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80633CF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80633cf0() {
}

/// Writes fixed values, starting at `+0x689`.
///
/// # Original (untabled)
/// - Address: `0x80633E40` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_689_80633e40(this: usize) {
    write_u8(this + 0x689, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80634040` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80634040() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80634190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80634190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806341A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806341a0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806341B0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806341b0(this: usize) -> u32 {
    let object_59c = read_u32(this + 0x59C) as usize;
    let method = read_u32(object_59c + 0x18) as usize;
    let result = call2(method, (this + 0x59C) as u32, platform::rel(0x8082_6748u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806341D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806341d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806343C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806343c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806344B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806344b0() {
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x806344C0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_800b44d0_806344c0(this: usize) -> u32 {
    let field_6c8 = read_u32(this + 0x6C8);
    let field_614 = read_u32((((this as u32).wrapping_add(field_6c8 << 2)).wrapping_add(0x614)) as usize);
    let result = call3(0x800B_44D0, field_614, 0, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x80634680` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_80634680() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80634690` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c92f0_80634690(this: usize) -> u32 {
    let field_6c8 = read_u32(this + 0x6C8);
    let result = call3(0x800C_92F0, (this + 0x404) as u32, field_6c8.wrapping_add(0xA), 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80634710` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80634710() {
}

/// Writes fixed values, starting at `+0x266`.
///
/// # Original (untabled)
/// - Address: `0x80634A00` (`d_basesNP`), 276 bytes.
pub unsafe fn reset_266_80634a00(this: usize) {
    let object_64c = read_u32(this + 0x64C) as usize;
    write_u8(object_64c + 0x266, 0);
    let object_64c_2 = read_u32(this + 0x64C) as usize;
    write_u8(object_64c_2 + 0x269, 1);
    let object_74 = read_u32(this + 0x74) as usize;
    write_u8(object_74 + 0x298, 1);
    let object_84 = read_u32(this + 0x84) as usize;
    write_u8(object_84 + 0x2A0, 1);
    let object_94 = read_u32(this + 0x94) as usize;
    write_u8(object_94 + 0x26C, 1);
    let global = u32::from(read_u16(0x8042_8732));
    if global == 3 {
        let object_64c_3 = read_u32(this + 0x64C) as usize;
        write_u8(object_64c_3 + 0x26A, 0);
    }
    let object_650 = read_u32(this + 0x650) as usize;
    write_u8(object_650 + 0x266, 0);
    let object_650_2 = read_u32(this + 0x650) as usize;
    write_u8(object_650_2 + 0x269, 1);
    let object_78 = read_u32(this + 0x78) as usize;
    write_u8(object_78 + 0x298, 1);
    let object_88 = read_u32(this + 0x88) as usize;
    write_u8(object_88 + 0x2A0, 1);
    let object_98 = read_u32(this + 0x98) as usize;
    write_u8(object_98 + 0x26C, 1);
    let global_2 = u32::from(read_u16(0x8042_8732));
    if global_2 == 3 {
        let object_650_3 = read_u32(this + 0x650) as usize;
        write_u8(object_650_3 + 0x26A, 0);
    }
    let object_654 = read_u32(this + 0x654) as usize;
    write_u8(object_654 + 0x266, 0);
    let object_654_2 = read_u32(this + 0x654) as usize;
    write_u8(object_654_2 + 0x269, 1);
    let object_7c = read_u32(this + 0x7C) as usize;
    write_u8(object_7c + 0x298, 1);
    let object_8c = read_u32(this + 0x8C) as usize;
    write_u8(object_8c + 0x2A0, 1);
    let object_9c = read_u32(this + 0x9C) as usize;
    write_u8(object_9c + 0x26C, 1);
    let global_3 = u32::from(read_u16(0x8042_8732));
    if global_3 == 3 {
        let object_654_3 = read_u32(this + 0x654) as usize;
        write_u8(object_654_3 + 0x26A, 0);
    }
    let object_658 = read_u32(this + 0x658) as usize;
    write_u8(object_658 + 0x266, 0);
    let object_658_2 = read_u32(this + 0x658) as usize;
    write_u8(object_658_2 + 0x269, 1);
    let object_80 = read_u32(this + 0x80) as usize;
    write_u8(object_80 + 0x298, 1);
    let object_90 = read_u32(this + 0x90) as usize;
    write_u8(object_90 + 0x2A0, 1);
    let object_a0 = read_u32(this + 0xA0) as usize;
    write_u8(object_a0 + 0x26C, 1);
    let global_4 = u32::from(read_u16(0x8042_8732));
    if global_4 == 3 {
        let object_658_3 = read_u32(this + 0x658) as usize;
        write_u8(object_658_3 + 0x26A, 0);
    }
    write_u8(this + 0x687, 0);
    write_u8(this + 0x688, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80634B20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80634b20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80634B30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80634b30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80634B40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80634b40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80634B50` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80634b50(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80634BB0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80634bb0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80634BC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80634bc0(this: usize) -> u32 {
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
/// - Address: `0x80634BE0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80634be0(this: usize) -> u32 {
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
/// - Address: `0x80634C00` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80634c00(this: usize) -> u32 {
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
/// - Address: `0x80634C20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80634c20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80634C30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80634c30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80634C40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80634c40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80634C50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80634c50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80634C60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80634c60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806355E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806355e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80635670` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80635670() -> u32 {
    let result = call1(0x8016_28C0, 0xBC);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_56A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80635760` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80635760(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806358B0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_806358b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        write_u32(platform::rel(0x8082_6890usize), 0);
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

/// Writes fixed values, starting at `+0xB4`.
///
/// # Original (untabled)
/// - Address: `0x80635940` (`d_basesNP`), 60 bytes.
pub unsafe fn reset_b4_80635940(this: usize) -> u32 {
    let field_b4 = u32::from(read_u8(this + 0xB4));
    if field_b4 != 0 {
        return 1;
    }
    write_u8(this + 0xB4, 1);
    write_u8(this + 0xB7, 1);
    write_u8(this + 0xB6, 0);
    write_u8(this + 0xB8, 0);
    write_u32(this + 0xB0, 0);
    write_u8(this + 0xB9, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80635980` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80635980(arg3: u32) -> u32 {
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
/// - Address: `0x806359C0` (`d_basesNP`), 80 bytes.
pub unsafe fn call_slot_10_806359c0(this: usize) -> u32 {
    let field_b5 = u32::from(read_u8(this + 0xB5));
    if field_b5 != 0 {
        let field_b4 = u32::from(read_u8(this + 0xB4));
        if field_b4 != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method = read_u32(object_70 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
            return 1;
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80635A10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80635a10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80635A20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80635a20() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80635A30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80635a30() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635A40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635a40() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80635A50` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80635a50(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    let field_18 = read_u32(pointer + 0x18);
    write_u32(this + 0xB0, field_18);
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call3(method, (this + 0x70) as u32, platform::rel(0x8082_68E0u32), pointer as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80635A80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80635a80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635A90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635a90() {
}

/// Writes fixed values, starting at `+0xB8`.
///
/// # Original (untabled)
/// - Address: `0x80635AA0` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_b8_80635aa0(this: usize) -> u32 {
    write_u8(this + 0xB8, 1);
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u32(object_ac + 0x28C, 0x13);
    let object_ac_2 = read_u32(this + 0xAC) as usize;
    write_u8(object_ac_2 + 0x295, 1);
    object_ac_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80635AC0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_80635ac0(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    let field_297 = u32::from(read_u8(object_ac + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_6920u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635AF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635af0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635B00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635b00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635C00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635c00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635C10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635c10() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80635C20` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_virtual_80635c20(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    let field_297 = u32::from(read_u8(object_ac + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let field_284 = read_u32(object_ac + 0x284);
    if field_284 == 1 {
        let object_70 = read_u32(this + 0x70) as usize;
        let method = read_u32(object_70 + 0x18) as usize;
        let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_69A0u32));
        return result;
    }
    write_u8(this + 0xB7, 0);
    let object_70_2 = read_u32(this + 0x70) as usize;
    let method_2 = read_u32(object_70_2 + 0x18) as usize;
    let result_2 = call2(method_2, (this + 0x70) as u32, platform::rel(0x8082_6A60u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635c80() {
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x80635C90` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_28c_80635c90(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u32(object_ac + 0x28C, 0x14);
    let object_ac_2 = read_u32(this + 0xAC) as usize;
    write_u8(object_ac_2 + 0x295, 1);
    object_ac_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80635CB0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_80635cb0(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    let field_297 = u32::from(read_u8(object_ac + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_69E0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635CE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635ce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635CF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635cf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635E20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635e20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635E30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635e30() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80635E40` (`d_basesNP`), 76 bytes.
pub unsafe fn call_slot_18_80635e40(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    let field_297 = u32::from(read_u8(object_ac + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let field_284 = read_u32(object_ac + 0x284);
    if field_284 == 1 {
        write_u8(this + 0xB7, 0);
    } else {
        write_u8(this + 0xB7, 1);
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_6A60u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635e90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635F40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635f40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80635F50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80635f50() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80635F60` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80635f60(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80635FC0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80635fc0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80635FD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80635fd0(this: usize) -> u32 {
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
/// - Address: `0x80635FF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80635ff0(this: usize) -> u32 {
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
/// - Address: `0x80636010` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80636010(this: usize) -> u32 {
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
/// - Address: `0x80636030` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80636030(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80636040` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80636040(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80636050` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80636050(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80636060` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80636060(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80636070` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80636070(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80636080` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80636080(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80636090` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80636090(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806360A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806360a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806367C0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806367c0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_E558u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80636840` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80636840(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806368D0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806368d0() -> u32 {
    let result = call1(0x8016_28C0, 0x8E0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_6900usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80636B20` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8015f9f0_80636b20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x6A8) != 0 {
            if arg3.wrapping_add(0x6A8) != 0 {
                if arg3.wrapping_add(0x6C0) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x6C0), 0);
                }
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x208), platform::rel(0x8060_C0F0u32), 0x128, 4);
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
/// - Address: `0x80636BC0` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_80636cb0_80636bc0(this: usize) -> u32 {
    let field_8ac = u32::from(read_u8(this + 0x8AC));
    let chosen: u32;
    if field_8ac != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8063_6CB0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_6ec = read_u32(this + 0x6EC) as usize;
            let field_bb = u32::from(read_u8(object_6ec + 0xBB));
            write_u8(object_6ec + 0xBB, (field_bb & 0xFE) as u8);
            let object_6f0 = read_u32(this + 0x6F0) as usize;
            let field_bb_2 = u32::from(read_u8(object_6f0 + 0xBB));
            write_u8(object_6f0 + 0xBB, (field_bb_2 & 0xFE) as u8);
            let object_6f4 = read_u32(this + 0x6F4) as usize;
            let field_bb_3 = u32::from(read_u8(object_6f4 + 0xBB));
            write_u8(object_6f4 + 0xBB, (field_bb_3 & 0xFE) as u8);
            let object_6f8 = read_u32(this + 0x6F8) as usize;
            let field_bb_4 = u32::from(read_u8(object_6f8 + 0xBB));
            write_u8(object_6f8 + 0xBB, (field_bb_4 & 0xFE) as u8);
            write_u32(this + 0x7DC, 0xFFFF_FFFF);
            write_u32(this + 0x818, 0xFFFF_FFFF);
            write_u32(this + 0x854, 0xFFFF_FFFF);
            write_u32(this + 0x890, 0xFFFF_FFFF);
            call3(platform::rel(0x8063_6F30usize), this as u32, field_bb_4 & 0xFE, object_6f8 as u32);
            let object_6e4 = read_u32(this + 0x6E4) as usize;
            let field_bb_5 = u32::from(read_u8(object_6e4 + 0xBB));
            write_u8(object_6e4 + 0xBB, (field_bb_5 & 0xFE) as u8);
            write_u8(this + 0x8AC, 1);
            write_u8(this + 0x8AD, 0);
            write_u8(this + 0x8B0, 0);
            call3(0x800C_9500, (this + 0x70) as u32, field_bb_5 & 0xFE, object_6e4 as u32);
            write_u8(this + 0x8B1, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80636E00` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_80636e00(arg3: u32) -> u32 {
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
/// - Address: `0x80636E60` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_800c9560_80636e60(this: usize) -> u32 {
    let field_8ac = u32::from(read_u8(this + 0x8AC));
    if field_8ac != 0 {
        let object_6a8 = read_u32(this + 0x6A8) as usize;
        let method = read_u32(object_6a8 + 0x10) as usize;
        call1(method, (this + 0x6A8) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
        call1(platform::rel(0x8063_77A0usize), this as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80636ED0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80636ed0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80636EE0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80636ee0(this: usize) -> u32 {
    let field_8ac = u32::from(read_u8(this + 0x8AC));
    if field_8ac != 0 {
        let field_8ad = u32::from(read_u8(this + 0x8AD));
        if field_8ad != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80636F20` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80636f20(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80637EB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80637eb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80637EC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80637ec0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80637FC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80637fc0(this: usize) -> u32 {
    let field_8b0 = u32::from(read_u8(this + 0x8B0));
    if field_8b0 == 0 {
        return this as u32;
    }
    write_u8(this + 0x8AD, 1);
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method = read_u32(object_6a8 + 0x18) as usize;
    let result = call2(method, (this + 0x6A8) as u32, platform::rel(0x8082_6B20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80637FF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80637ff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806380B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806380b0() {
}

/// Writes fixed values, starting at `+0x8AE`.
///
/// # Original (untabled)
/// - Address: `0x806380C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8ae_806380c0(this: usize) {
    write_u8(this + 0x8AE, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806380D0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806380d0(this: usize) -> u32 {
    let field_8ae = u32::from(read_u8(this + 0x8AE));
    if field_8ae == 0 {
        return this as u32;
    }
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method = read_u32(object_6a8 + 0x18) as usize;
    let result = call2(method, (this + 0x6A8) as u32, platform::rel(0x8082_6BA0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638100` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638100() {
}

/// Writes fixed values, starting at `+0x8C0`.
///
/// # Original (untabled)
/// - Address: `0x80638110` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8c0_80638110(this: usize) {
    write_u32(this + 0x8C0, 0);
}

/// Calls `0x80637050`.
///
/// # Original (untabled)
/// - Address: `0x806383B0` (`d_basesNP`), 36 bytes.
pub unsafe fn call_80637050_806383b0(this: usize) -> u32 {
    let field_7cc = read_u32(this + 0x7CC);
    let field_808 = read_u32(this + 0x808);
    let field_844 = read_u32(this + 0x844);
    let field_880 = read_u32(this + 0x880);
    write_u32(this + 0x7C8, field_7cc);
    write_u32(this + 0x804, field_808);
    write_u32(this + 0x840, field_844);
    write_u32(this + 0x87C, field_880);
    let result = call4(platform::rel(0x8063_7050usize), this as u32, field_844, field_808, field_7cc);
    result
}

/// Writes fixed values, starting at `+0x8AE`.
///
/// # Original (untabled)
/// - Address: `0x806383E0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8ae_806383e0(this: usize) {
    write_u8(this + 0x8AE, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806383F0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806383f0(this: usize) -> u32 {
    let field_8ae = u32::from(read_u8(this + 0x8AE));
    if field_8ae == 0 {
        return this as u32;
    }
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method = read_u32(object_6a8 + 0x18) as usize;
    let result = call2(method, (this + 0x6A8) as u32, platform::rel(0x8082_6C20u32));
    result
}

/// Writes fixed values, starting at `+0x8C4`.
///
/// # Original (untabled)
/// - Address: `0x80638420` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_8c4_80638420(this: usize) {
    write_u32(this + 0x8C4, 0);
    write_u32(this + 0x8C8, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638570() {
}

/// Calls `0x80195380`.
///
/// # Original (untabled)
/// - Address: `0x80638580` (`d_basesNP`), 20 bytes.
pub unsafe fn call_80195380_80638580() -> u32 {
    let global = read_u32(0x8042_A488);
    let result = call3(0x8019_5380, global, 0x98, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638660` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638660() {
}

/// Writes fixed values, starting at `+0x8AE`.
///
/// # Original (untabled)
/// - Address: `0x80638670` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8ae_80638670(this: usize) {
    write_u8(this + 0x8AE, 0);
}

/// Calls `0x80637310`.
///
/// # Original (untabled)
/// - Address: `0x80638710` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80637310_80638710(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8063_7310usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638ac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638C70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638c70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638e90() {
}

/// Writes fixed values, starting at `+0x8CC`.
///
/// # Original (untabled)
/// - Address: `0x80638EA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8cc_80638ea0(this: usize) {
    write_u32(this + 0x8CC, 0x1E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80638EB0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80638eb0(this: usize) -> u32 {
    let field_8cc = read_u32(this + 0x8CC);
    if field_8cc != 0 {
        write_u32(this + 0x8CC, field_8cc.wrapping_sub(1));
        return this as u32;
    }
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method = read_u32(object_6a8 + 0x18) as usize;
    let result = call2(method, (this + 0x6A8) as u32, platform::rel(0x8082_6E20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80638EF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80638ef0() {
}

/// Writes fixed values, starting at `+0x8B1`.
///
/// # Original (untabled)
/// - Address: `0x806391E0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8b1_806391e0(this: usize) {
    write_u8(this + 0x8B1, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806391F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806391f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80639200` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80639200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80639210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80639210() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80639220` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80639220(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80639280` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80639280(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80639290` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80639290(this: usize) -> u32 {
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
/// - Address: `0x806392B0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806392b0(this: usize) -> u32 {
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
/// - Address: `0x806392D0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806392d0(this: usize) -> u32 {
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
/// - Address: `0x806392F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806392f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80639300` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80639300(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80639310` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80639310(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80639320` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80639320(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80639330` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80639330(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80639340` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80639340(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80639350` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80639350(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80639360` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80639360(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063A060` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8063a060(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8063A0F0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8063a0f0() -> u32 {
    let result = call1(0x8016_28C0, 0x344);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_A120usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063A320` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_8063a320(arg3: u32, arg4: u32) {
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
/// - Address: `0x8063A3B0` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_8063a470_8063a3b0(this: usize) -> u32 {
    let field_33c = u32::from(read_u8(this + 0x33C));
    let chosen: u32;
    if field_33c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8063_A470usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_24c = read_u32(this + 0x24C) as usize;
            let field_bb = u32::from(read_u8(object_24c + 0xBB));
            write_u8(object_24c + 0xBB, (field_bb & 0xFE) as u8);
            let object_250 = read_u32(this + 0x250) as usize;
            let field_bb_2 = u32::from(read_u8(object_250 + 0xBB));
            write_u8(object_250 + 0xBB, (field_bb_2 & 0xFE) as u8);
            let object_254 = read_u32(this + 0x254) as usize;
            let field_bb_3 = u32::from(read_u8(object_254 + 0xBB));
            write_u8(object_254 + 0xBB, (field_bb_3 & 0xFE) as u8);
            let object_258 = read_u32(this + 0x258) as usize;
            let field_bb_4 = u32::from(read_u8(object_258 + 0xBB));
            write_u8(object_258 + 0xBB, (field_bb_4 & 0xFE) as u8);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb_5 = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb_5 & 0xFE) as u8);
            write_u8(this + 0x33C, 1);
            write_u8(this + 0x33D, 0);
            write_u8(this + 0x340, 0);
            call4(0x800C_9500, (this + 0x70) as u32, 1, field_bb_5 & 0xFE, object_244 as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063A5C0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_8063a5c0(this: usize) -> u32 {
    let field_33c = u32::from(read_u8(this + 0x33C));
    if field_33c != 0 {
        let object_208 = read_u32(this + 0x208) as usize;
        let method = read_u32(object_208 + 0x10) as usize;
        call1(method, (this + 0x208) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8063A620` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8063a620(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8063A630` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8063a630(this: usize) -> u32 {
    let field_33c = u32::from(read_u8(this + 0x33C));
    if field_33c != 0 {
        let field_33d = u32::from(read_u8(this + 0x33D));
        if field_33d != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8063A670` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8063a670(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063A950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063a950() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063ABC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8063abc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063ABD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063abd0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063AC90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8063ac90(this: usize) -> u32 {
    let field_340 = u32::from(read_u8(this + 0x340));
    if field_340 == 0 {
        return this as u32;
    }
    write_u8(this + 0x33D, 1);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_6F20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063ACC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063acc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063ACD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063acd0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063ACE0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_8063ace0(this: usize) -> u32 {
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_6F60u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063AD00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ad00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063AD10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ad10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063AD20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ad20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063AD30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ad30() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8063AD40` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8063ad40(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8063ADA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8063ada0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063ADB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8063adb0(this: usize) -> u32 {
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
/// - Address: `0x8063ADD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8063add0(this: usize) -> u32 {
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
/// - Address: `0x8063ADF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8063adf0(this: usize) -> u32 {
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
/// - Address: `0x8063AE10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8063ae10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8063AE20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8063ae20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8063AE30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8063ae30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8063AE40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8063ae40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8063AE50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8063ae50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063AE60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8063ae60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8063AE70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8063ae70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8063AE80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8063ae80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063B2B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8063b2b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8063B340` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8063b340() -> u32 {
    let result = call1(0x8016_28C0, 0x958);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_B370usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063B570` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_8063b570(arg3: u32, arg4: u32) {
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
/// - Address: `0x8063B600` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8063b680_8063b600(this: usize) -> u32 {
    let field_91c = u32::from(read_u8(this + 0x91C));
    let chosen: u32;
    if field_91c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8063_B680usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_24c = read_u32(this + 0x24C) as usize;
            let field_bb = u32::from(read_u8(object_24c + 0xBB));
            write_u8(object_24c + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x91C, 1);
            write_u8(this + 0x91D, 0);
            write_u8(this + 0x91E, 0);
            call4(0x800C_9500, (this + 0x70) as u32, 1, field_bb & 0xFE, object_24c as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063B7A0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8006c5c0_8063b7a0(arg3: u32) -> u32 {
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

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063B800` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_8063b800(this: usize) -> u32 {
    let field_91c = u32::from(read_u8(this + 0x91C));
    if field_91c != 0 {
        let field_91d = u32::from(read_u8(this + 0x91D));
        if field_91d != 0 {
            let object_208 = read_u32(this + 0x208) as usize;
            let method = read_u32(object_208 + 0x10) as usize;
            call1(method, (this + 0x208) as u32);
        }
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8063B870` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8063b870(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8063B880` (`d_basesNP`), 52 bytes.
pub unsafe fn call_80006ea0_8063b880(this: usize) -> u32 {
    let field_91c = u32::from(read_u8(this + 0x91C));
    if field_91c != 0 {
        call1(0x8000_6EA0, (this + 0x70) as u32);
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8063B8C0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8063b8c0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063C5D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8063c5d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C5E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c5e0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8063C5F0` (`d_basesNP`), 36 bytes.
pub unsafe fn call_800c92f0_8063c5f0(this: usize) -> u32 {
    let object_24c = read_u32(this + 0x24C) as usize;
    let field_bb = u32::from(read_u8(object_24c + 0xBB));
    write_u8(object_24c + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let result = call4(0x800C_92F0, (this + 0x70) as u32, 0, 0, object_24c as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c680() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8063C690` (`d_basesNP`), 36 bytes.
pub unsafe fn call_800c92f0_8063c690(this: usize) -> u32 {
    let object_24c = read_u32(this + 0x24C) as usize;
    let field_bb = u32::from(read_u8(object_24c + 0xBB));
    write_u8(object_24c + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    let result = call4(0x800C_92F0, (this + 0x70) as u32, 0, 0, object_24c as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C760` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c760() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8063C770` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8063c770(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 1, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C7E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c7e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c890() {
}

/// Stores to `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x8063C960` (`d_basesNP`), 20 bytes.
pub unsafe fn set_bb_8063c960(this: usize) -> u32 {
    let object_288 = read_u32(this + 0x288) as usize;
    let field_bb = u32::from(read_u8(object_288 + 0xBB));
    write_u8(object_288 + 0xBB, (field_bb & 0xFE) as u8);
    object_288 as u32
}

/// Writes fixed values, starting at `+0x924`.
///
/// # Original (untabled)
/// - Address: `0x8063C980` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_924_8063c980(this: usize) {
    write_u32(this + 0x924, 0x28);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063C9E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063c9e0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8063C9F0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8063c9f0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 6, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063CA60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ca60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063CD40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063cd40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063CF60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063cf60() {
}

/// Writes fixed values, starting at `+0x924`.
///
/// # Original (untabled)
/// - Address: `0x8063CF70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_924_8063cf70(this: usize) {
    write_u32(this + 0x924, 0x28);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063CFD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063cfd0() {
}

/// Writes fixed values, starting at `+0x8AE`.
///
/// # Original (untabled)
/// - Address: `0x8063CFE0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_8ae_8063cfe0(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    write_u8(object_244 + 0x8AE, 1);
    object_244 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063CFF0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_8063cff0(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_8ae = u32::from(read_u8(object_244 + 0x8AE));
    if field_8ae != 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_72A0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d020() {
}

/// Writes fixed values, starting at `+0x924`.
///
/// # Original (untabled)
/// - Address: `0x8063D030` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_924_8063d030(this: usize) {
    write_u32(this + 0x924, 0x28);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d090() {
}

/// Writes fixed values, starting at `+0x8AE`.
///
/// # Original (untabled)
/// - Address: `0x8063D0A0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_8ae_8063d0a0(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    write_u8(object_244 + 0x8AE, 1);
    object_244 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063D0B0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_8063d0b0(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_8ae = u32::from(read_u8(object_244 + 0x8AE));
    if field_8ae != 0 {
        return this as u32;
    }
    write_u32(this + 0x93C, 1);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7120u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D0F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d0f0() {
}

/// Writes fixed values, starting at `+0x8AF`.
///
/// # Original (untabled)
/// - Address: `0x8063D100` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_8af_8063d100(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    write_u8(object_244 + 0x8AF, 1);
    object_244 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063D110` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_8063d110(this: usize) -> u32 {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_8af = u32::from(read_u8(object_244 + 0x8AF));
    if field_8af != 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7360u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d150() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D230` (`d_basesNP`), 40 bytes.
pub unsafe fn do_nothing_8063d230() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063D240` (`d_basesNP`), 24 bytes.
pub unsafe fn step_through_8063c160_8063d240(arg3: u32) -> u32 {
    let global = read_u32(0x8042_9F80);
    if global & 0x20 != 0 {
        let result = call1(platform::rel(0x8063_C160usize), arg3);
        return result;
    }
    let result_2 = call1(platform::rel(0x8063_C260usize), arg3);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D4A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d4a0() {
}

/// Stores 2 fields, starting at `+0xB8F`.
///
/// # Original (untabled)
/// - Address: `0x8063D4B0` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_b8f_8063d4b0() -> u32 {
    let pointer = read_u32(0x8042_9FB8) as usize;
    let pointer_2 = read_u32(0x8042_A2D8) as usize;
    let field_78 = read_u32(pointer + 0x78);
    write_u8(pointer_2 + 0xB8F, 1);
    write_u32(pointer_2 + 0xB50, field_78);
    field_78
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D590` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d590() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D5A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d5a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D5B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d5b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063D5C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063d5c0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8063D5D0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8063d5d0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8063D630` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8063d630(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063D640` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8063d640(this: usize) -> u32 {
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
/// - Address: `0x8063D660` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8063d660(this: usize) -> u32 {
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
/// - Address: `0x8063D680` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8063d680(this: usize) -> u32 {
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
/// - Address: `0x8063D6A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8063d6a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8063D6B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8063d6b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8063D6C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8063d6c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8063D6D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8063d6d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8063D6E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8063d6e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063D6F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8063d6f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8063D700` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8063d700(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8063D710` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8063d710(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063E700` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8063e700(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8063E790` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8063e790() -> u32 {
    let result = call1(0x8016_28C0, 0x280);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_E7C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063E9C0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_8063e9c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063EA50` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_8063eaf0_8063ea50(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    let chosen: u32;
    if field_268 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8063_EAF0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x268, 1);
            write_u8(this + 0x269, 0);
            write_u8(this + 0x26A, 0);
            write_u8(this + 0x26B, 0);
            write_u32(this + 0x26C, 0);
            call3(0x800C_93D0, (this + 0xAC) as u32, 0, 0);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063EC30` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_8063ec30(arg3: u32) -> u32 {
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
/// - Address: `0x8063EC70` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_8063ec70(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    if field_268 != 0 {
        let field_269 = u32::from(read_u8(this + 0x269));
        if field_269 != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method = read_u32(object_70 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method_2 = read_u32(object_b4 + 0x10) as usize;
            call1(method_2, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8063ECE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8063ece0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8063ECF0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8063ecf0(this: usize) -> u32 {
    let field_268 = u32::from(read_u8(this + 0x268));
    if field_268 != 0 {
        let field_269 = u32::from(read_u8(this + 0x269));
        if field_269 != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8063ED30` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8063ed30(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063ED40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ed40() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063ED50` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_virtual_8063ed50(this: usize) -> u32 {
    let field_26a = u32::from(read_u8(this + 0x26A));
    if field_26a == 0 {
        return this as u32;
    }
    write_u8(this + 0x26A, 0);
    write_u8(this + 0x26B, 0);
    write_u32(this + 0x270, 0);
    let global = read_u32(0x8042_9F80);
    if global & 0x10 != 0 {
        let object_260 = read_u32(this + 0x260) as usize;
        let field_bb = u32::from(read_u8(object_260 + 0xBB));
        write_u8(object_260 + 0xBB, (field_bb & 0xFE) as u8);
        let object_264 = read_u32(this + 0x264) as usize;
        let field_bb_2 = u32::from(read_u8(object_264 + 0xBB));
        write_u8(object_264 + 0xBB, ((field_bb_2 & 0xFE) | 1) as u8);
        let field_26c = read_u32(this + 0x26C);
        if field_26c != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method = read_u32(object_70 + 0x18) as usize;
            let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_74E0u32));
            return result;
        }
        write_u32(this + 0x26C, 1);
    } else {
        let object_260_2 = read_u32(this + 0x260) as usize;
        let field_bb_3 = u32::from(read_u8(object_260_2 + 0xBB));
        write_u8(object_260_2 + 0xBB, ((field_bb_3 & 0xFE) | 1) as u8);
        let object_264_2 = read_u32(this + 0x264) as usize;
        let field_bb_4 = u32::from(read_u8(object_264_2 + 0xBB));
        write_u8(object_264_2 + 0xBB, (field_bb_4 & 0xFE) as u8);
    }
    let object_70_2 = read_u32(this + 0x70) as usize;
    let method_2 = read_u32(object_70_2 + 0x18) as usize;
    let result_2 = call2(method_2, (this + 0x70) as u32, platform::rel(0x8082_74E0u32));
    result_2
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8063EE00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8063ee00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063EE10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063ee10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063EEF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063eef0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8063EF00` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8063ef00(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0xAC), 1, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8063EF70` (`d_basesNP`), 32 bytes.
pub unsafe fn call_8010c780_8063ef70(this: usize) -> u32 {
    write_u32(this + 0x274, 0xFFFF_FFFF);
    write_u32(this + 0x27C, 1);
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063F0F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063f0f0() {
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x8063F100` (`d_basesNP`), 28 bytes.
pub unsafe fn call_800b44d0_8063f100(this: usize) -> u32 {
    let field_26c = read_u32(this + 0x26C);
    let field_244 = read_u32((((this as u32).wrapping_add(field_26c << 2)).wrapping_add(0x244)) as usize);
    let result = call3(0x800B_44D0, field_244, 0, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8063F2D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_8063f2d0() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x8063F2E0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800b44d0_8063f2e0(this: usize) -> u32 {
    let field_26c = read_u32(this + 0x26C);
    let field_244 = read_u32((((this as u32).wrapping_add(field_26c.wrapping_add(3) << 2)).wrapping_add(0x244)) as usize);
    let result = call4(0x800B_44D0, field_244, 0, 0, field_26c);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8063F440` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_8063f440() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8063F540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8063f540() {
}

/// Writes fixed values, starting at `+0x269`.
///
/// # Original (untabled)
/// - Address: `0x8063F650` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_269_8063f650(this: usize) {
    let global = u32::from(read_u16(0x8042_8732));
    if global != 0xB {
        write_u8(this + 0x269, 0);
    }
    write_u8(this + 0x26B, 1);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8063F680` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8063f680(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8063F6E0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8063f6e0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063F6F0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8063f6f0(this: usize) -> u32 {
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
/// - Address: `0x8063F710` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8063f710(this: usize) -> u32 {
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
/// - Address: `0x8063F730` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8063f730(this: usize) -> u32 {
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
/// - Address: `0x8063F750` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8063f750(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8063F760` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8063f760(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8063F770` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8063f770(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8063F780` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8063f780(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8063F790` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8063f790(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8063F7A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8063f7a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8063F7B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8063f7b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8063F7C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8063f7c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063FEE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8063fee0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8063FF70` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8063ff70() -> u32 {
    let result = call1(0x8016_28C0, 0x280);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8063_FFA0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8063FFF0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_8063fff0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80640330` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_800c9560_80640330(this: usize) -> u32 {
    let field_27c = u32::from(read_u8(this + 0x27C));
    if field_27c != 0 {
        call1(0x800C_9560, (this + 0x74) as u32);
        let object_7c = read_u32(this + 0x7C) as usize;
        let method = read_u32(object_7c + 0x10) as usize;
        call1(method, (this + 0x74) as u32);
    }
    1
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80640390` (`d_basesNP`), 52 bytes.
pub unsafe fn call_80006ea0_80640390(this: usize) -> u32 {
    let field_27c = u32::from(read_u8(this + 0x27C));
    if field_27c != 0 {
        call1(0x8000_6EA0, (this + 0x74) as u32);
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806403D0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806403d0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80640450` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80640450() -> u32 {
    let result = call1(0x8016_28C0, 0x2B8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8064_0480usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80640680` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80640680(arg3: u32, arg4: u32) {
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
/// - Address: `0x80640990` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80640990(arg3: u32) -> u32 {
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
/// - Address: `0x806409D0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8005cc00_806409d0(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    if field_278 != 0 {
        let field_285 = u32::from(read_u8(this + 0x285));
        if field_285 != 0 {
            let global = read_u32(0x8042_9C94);
            let result = call1(0x8005_CC00, global);
            write_u8(this + 0x286, result as u8);
        }
        let object_208 = read_u32(this + 0x208) as usize;
        let method = read_u32(object_208 + 0x10) as usize;
        call1(method, (this + 0x208) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80640A60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80640a60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80640A70` (`d_basesNP`), 52 bytes.
pub unsafe fn call_80006ea0_80640a70(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    if field_278 != 0 {
        call1(0x8000_6EA0, (this + 0x70) as u32);
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80640AB0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80640ab0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80640C30` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80640c30(this: usize) -> u32 {
    let field_279 = u32::from(read_u8(this + 0x279));
    if field_279 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7700u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80640C60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80640c60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80640C70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80640c70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80640D70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80640d70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80640E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80640e90() {
}

/// Writes fixed values, starting at `+0x27E`.
///
/// # Original (untabled)
/// - Address: `0x806410C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_27e_806410c0(this: usize) {
    write_u8(this + 0x27E, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80641230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80641230() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80641240` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80641240(this: usize) -> u32 {
    let field_286 = u32::from(read_u8(this + 0x286));
    if field_286 == 0 {
        return this as u32;
    }
    write_u8(this + 0x285, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7840u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80641270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80641270() {
}

/// Writes fixed values, starting at `+0x280`.
///
/// # Original (untabled)
/// - Address: `0x806413C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_280_806413c0(this: usize) {
    write_u8(this + 0x280, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806413D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806413d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806413E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806413e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806413F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806413f0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80641400` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80641400(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80641460` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80641460(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80641470` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80641470(this: usize) -> u32 {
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
/// - Address: `0x80641490` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80641490(this: usize) -> u32 {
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
/// - Address: `0x806414B0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806414b0(this: usize) -> u32 {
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
/// - Address: `0x806414D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806414d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806414E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806414e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806414F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806414f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80641500` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80641500(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80641510` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80641510(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80641520` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80641520(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80641530` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80641530(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80641540` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80641540(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80641C60` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80641c60(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80641CF0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80641cf0() -> u32 {
    let result = call1(0x8016_28C0, 0x8E0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8064_1D20usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80641EB0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80641eb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80642000` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802d7b20_80642000(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x77C) != 0 {
            if arg3.wrapping_add(0x77C) != 0 {
                call2(0x802D_7B20, arg3.wrapping_add(0x77C), 0);
            }
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x32C), platform::rel(0x8064_1E50u32), 0x114, 4);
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

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80642410` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80642410(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80642420` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80642420(this: usize) -> u32 {
    let field_8dc = u32::from(read_u8(this + 0x8DC));
    if field_8dc != 0 {
        let field_8dd = u32::from(read_u8(this + 0x8DD));
        if field_8dd != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80642460` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80642460(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80643450` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80643450(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80643460` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80643460() {
}

/// Writes fixed values, starting at `+0x8A4`.
///
/// # Original (untabled)
/// - Address: `0x806436F0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_8a4_806436f0(this: usize) {
    write_u32(this + 0x8A4, 0xFFFF_FFFF);
    write_u8(this + 0x8DE, 0);
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x80643840` (`d_basesNP`), 44 bytes.
pub unsafe fn call_800b44d0_80643840(this: usize) -> u32 {
    let field_8a0 = read_u32(this + 0x8A0);
    let field_7f837c58 = read_u32(((field_8a0 << 2).wrapping_add(platform::rel(0x807C_83A8u32))) as usize);
    let field_284 = read_u32((((this as u32).wrapping_add(field_7f837c58 << 2)).wrapping_add(0x284)) as usize);
    let result = call4(0x800B_44D0, field_284, 0, 0, platform::rel(0x807C_83A8u32));
    result
}

/// Writes fixed values, starting at `+0x8DE`.
///
/// # Original (untabled)
/// - Address: `0x80643870` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_8de_80643870(this: usize) {
    write_u8(this + 0x8DE, 0);
    write_u32(this + 0x314, 0);
}

/// Writes fixed values, starting at `+0x8AC`.
///
/// # Original (untabled)
/// - Address: `0x80643A90` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_8ac_80643a90(this: usize) {
    write_u32(this + 0x8AC, 0x28);
    write_u8(this + 0x8DE, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80643AB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80643ab0() {
}

/// Writes fixed values, starting at `+0x8AC`.
///
/// # Original (untabled)
/// - Address: `0x80643C70` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_8ac_80643c70(this: usize) {
    write_u32(this + 0x8AC, 5);
    write_u8(this + 0x8DE, 1);
}

/// Stores to `+0xAF8`.
///
/// # Original (untabled)
/// - Address: `0x80643F00` (`d_basesNP`), 20 bytes.
pub unsafe fn set_af8_80643f00(this: usize) -> u32 {
    let field_8a0 = read_u32(this + 0x8A0);
    let pointer = read_u32(0x8042_9F7C) as usize;
    write_u32(pointer + 0xAF8, field_8a0);
    pointer as u32
}

/// Writes fixed values, starting at `+0x8A8`.
///
/// # Original (untabled)
/// - Address: `0x80643F20` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8a8_80643f20(this: usize) {
    write_u32(this + 0x8A8, 0x78);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80644000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80644000() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80644010` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80644010(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80644020` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80644020(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80644030` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80644030(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80644090` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80644090(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806440A0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806440a0(this: usize) -> u32 {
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
/// - Address: `0x806440C0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806440c0(this: usize) -> u32 {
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
/// - Address: `0x806440E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806440e0(this: usize) -> u32 {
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
/// - Address: `0x80644100` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80644100(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80644110` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80644110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80644120` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80644120(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80644130` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80644130(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80644140` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80644140(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80644150` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80644150(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806448A0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806448a0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807E_20E0u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80644920` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80644920(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806449B0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806449b0() -> u32 {
    let result = call1(0x8016_28C0, 0x280);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8064_49E0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80644A30` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_80644a30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80644B30`.
///
/// # Original (untabled)
/// - Address: `0x80644AA0` (`d_basesNP`), 132 bytes.
pub unsafe fn call_80644b30_80644aa0(this: usize) -> u32 {
    let field_260 = u32::from(read_u8(this + 0x260));
    let chosen: u32;
    if field_260 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8064_4B30usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x260, 1);
            let object_208 = read_u32(this + 0x208) as usize;
            write_u8(this + 0x261, 0);
            write_u8(this + 0x262, 0);
            write_u8(this + 0x7C, 0x8E);
            let field_bb = u32::from(read_u8(object_208 + 0xBB));
            write_u8(object_208 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80644C00` (`d_basesNP`), 64 bytes.
pub unsafe fn step_through_8006c5c0_80644c00(arg3: u32) -> u32 {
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
/// - Address: `0x80644CA0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80644ca0(this: usize) -> u32 {
    let field_260 = u32::from(read_u8(this + 0x260));
    if field_260 != 0 {
        let field_261 = u32::from(read_u8(this + 0x261));
        if field_261 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80644CE0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80644ce0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80644EC0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80644ec0() -> u32 {
    let result = call1(0x8016_28C0, 0x24C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8064_4EF0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806450F0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_806450f0(arg3: u32, arg4: u32) {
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

/// Calls `0x80645200`.
///
/// # Original (untabled)
/// - Address: `0x80645180` (`d_basesNP`), 128 bytes.
pub unsafe fn call_80645200_80645180(this: usize) -> u32 {
    let field_248 = u32::from(read_u8(this + 0x248));
    let chosen: u32;
    if field_248 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8064_5200usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x248, 1);
            let object_244 = read_u32(this + 0x244) as usize;
            write_u8(this + 0x249, 0);
            write_u8(this + 0x24A, 0);
            write_u8(this + 0x7C, 0x82);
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
/// - Address: `0x806452D0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806452d0(arg3: u32) -> u32 {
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
/// - Address: `0x80645310` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_800c9560_80645310(this: usize) -> u32 {
    let field_248 = u32::from(read_u8(this + 0x248));
    if field_248 != 0 {
        let object_208 = read_u32(this + 0x208) as usize;
        let method = read_u32(object_208 + 0x10) as usize;
        call1(method, (this + 0x208) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78 = read_u32(this + 0x78) as usize;
        let method_2 = read_u32(object_78 + 0x10) as usize;
        call1(method_2, (this + 0x70) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80645380` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80645380(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80645390` (`d_basesNP`), 52 bytes.
pub unsafe fn call_80006ea0_80645390(this: usize) -> u32 {
    let field_248 = u32::from(read_u8(this + 0x248));
    if field_248 != 0 {
        call1(0x8000_6EA0, (this + 0x70) as u32);
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806453D0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806453d0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80645430` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80645430(this: usize) -> u32 {
    let field_249 = u32::from(read_u8(this + 0x249));
    if field_249 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7B50u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80645460` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80645460(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80645470` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80645470() {
}

/// Writes fixed values, starting at `+0x24B`.
///
/// # Original (untabled)
/// - Address: `0x80645540` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_24b_80645540(this: usize) {
    write_u8(this + 0x24B, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80645550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80645550() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80645560` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80645560(this: usize) -> u32 {
    let field_24a = u32::from(read_u8(this + 0x24A));
    if field_24a == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7BD0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80645590` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80645590() {
}

/// Writes fixed values, starting at `+0x24B`.
///
/// # Original (untabled)
/// - Address: `0x80645640` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_24b_80645640(this: usize) {
    write_u8(this + 0x24B, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80645650` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80645650(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x806456B0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806456b0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806456C0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806456c0(this: usize) -> u32 {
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
/// - Address: `0x806456E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806456e0(this: usize) -> u32 {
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
/// - Address: `0x80645700` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80645700(this: usize) -> u32 {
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
/// - Address: `0x80645720` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80645720(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80645730` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80645730(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80645740` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80645740(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80645750` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80645750(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80645760` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80645760(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80645770` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80645770(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80645780` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80645780(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80645790` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80645790(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80645BC0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80645bc0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80645C50` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80645c50() -> u32 {
    let result = call1(0x8016_28C0, 0x260);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8064_5C80usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80645E80` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80645e80(arg3: u32, arg4: u32) {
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

/// Calls `0x80645F90`.
///
/// # Original (untabled)
/// - Address: `0x80645F10` (`d_basesNP`), 128 bytes.
pub unsafe fn call_80645f90_80645f10(this: usize) -> u32 {
    let field_258 = u32::from(read_u8(this + 0x258));
    let chosen: u32;
    if field_258 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8064_5F90usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x7C, 0x12);
            write_u8(this + 0x258, 1);
            write_u8(this + 0x259, 0);
            write_u8(this + 0x25A, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80646090` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_800c9560_80646090(this: usize) -> u32 {
    let field_258 = u32::from(read_u8(this + 0x258));
    if field_258 != 0 {
        let field_259 = u32::from(read_u8(this + 0x259));
        if field_259 != 0 {
            let field_25a = u32::from(read_u8(this + 0x25A));
            if field_25a == 0 {
                let object_208 = read_u32(this + 0x208) as usize;
                let method = read_u32(object_208 + 0x10) as usize;
                call1(method, (this + 0x208) as u32);
                call1(0x800C_9560, (this + 0x70) as u32);
            }
            let object_78 = read_u32(this + 0x78) as usize;
            let method_2 = read_u32(object_78 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80646110` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80646110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80646120` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80646120(this: usize) -> u32 {
    let field_258 = u32::from(read_u8(this + 0x258));
    if field_258 != 0 {
        let field_259 = u32::from(read_u8(this + 0x259));
        if field_259 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80646160` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80646160(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80646170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80646170() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80646220` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80646220(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80646230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80646230() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80646300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80646300() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80646360` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80646360(this: usize) -> u32 {
    let field_25c = read_u32(this + 0x25C);
    write_u32(this + 0x25C, field_25c.wrapping_add(1));
    if (field_25c.wrapping_add(1) as i32) < (0x12Cu32 as i32) {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_7CD0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80646390` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80646390() {
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x806463A0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_806463a0(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80646410` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80646410() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80646420` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80646420(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80646480` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80646480(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80646490` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80646490(this: usize) -> u32 {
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
/// - Address: `0x806464B0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_806464b0(this: usize) -> u32 {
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
/// - Address: `0x806464D0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_806464d0(this: usize) -> u32 {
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
/// - Address: `0x806464F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806464f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80646500` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80646500(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80646510` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80646510(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80646520` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80646520(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80646530` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80646530(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80646540` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80646540(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80646550` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80646550(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80646560` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80646560(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80646990` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80646990(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80646A20` (`d_basesNP`), 420 bytes.
pub unsafe fn create_80646a20() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80646BD0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80646bd0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80646C30` (`d_basesNP`), 92 bytes.
pub unsafe fn destroy_80646c30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_A030, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80646D50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80646d50(this: usize) {
    write_u32(this, 0xFFFF_FFFF);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80646D60` (`d_basesNP`), 180 bytes.
pub unsafe fn destroy_80646d60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x340), platform::rel(0x8064_6C90u32), 4, 0x14);
        call4(0x802D_CA98, arg3.wrapping_add(0x2F0), platform::rel(0x8064_6C90u32), 4, 0x14);
        call4(0x802D_CA98, arg3.wrapping_add(0x188), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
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

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80646E20` (`d_basesNP`), 420 bytes.
pub unsafe fn create_80646e20() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80646FD0` (`d_basesNP`), 420 bytes.
pub unsafe fn create_80646fd0() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80647180` (`d_basesNP`), 420 bytes.
pub unsafe fn create_80647180() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80647330` (`d_basesNP`), 420 bytes.
pub unsafe fn create_80647330() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806474E0` (`d_basesNP`), 420 bytes.
pub unsafe fn create_806474e0() -> u32 {
    let result = call1(0x8016_28C0, 0x0001_A500);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_34C8u32));
        call1(0x8006_9020, result.wrapping_add(0x3D0));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x47C));
        write_u32(result.wrapping_add(0x470) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x498) as usize, 0);
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        write_u32(result.wrapping_add(0x4A4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A8));
        write_u32(result.wrapping_add(0x49C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C4) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x514));
        call1(0x8006_9020, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        write_u32(result.wrapping_add(0x550) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x554));
        write_u32(result.wrapping_add(0x554) as usize, platform::rel(0x807E_35A8u32));
        call5(0x802D_C9A0, result.wrapping_add(0x59C), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x1130);
        write_u32(result.wrapping_add(0xD3DC) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0xD3E0) as usize, 0xFF);
        call1(0x8016_A010, result.wrapping_add(0xD3F0));
        write_u32(result.wrapping_add(0xD3F0) as usize, platform::rel(0x807E_35C8u32));
        call5(0x802D_C9A0, result.wrapping_add(0xD578), platform::rel(0x8060_1E60u32), platform::rel(0x8060_1CD0u32), 0xC, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD6E0), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        call5(0x802D_C9A0, result.wrapping_add(0xD730), platform::rel(0x8064_6D50u32), platform::rel(0x8064_6C90u32), 4, 0x14);
        write_u32(result.wrapping_add(0xD814) as usize, 0);
        write_u32(result.wrapping_add(0xD818) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80647DF0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_800edeb0_80647df0(this: usize) -> u32 {
    let field_1a4d8 = read_u32(this + 0x0001_A4D8);
    if field_1a4d8 == 0 {
        call2(0x800E_DEB0, (this + 0x514) as u32, (this + 0x0002_0000) as u32);
    }
    let field_1a4d0 = read_u32(this + 0x0001_A4D0);
    if field_1a4d0 == 1 {
        let field_1a4d4 = read_u32(this + 0x0001_A4D4);
        let global = read_u32(0x8042_A100);
        call2(0x800E_BB30, global, field_1a4d4);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80648890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80648890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806488A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806488a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806488B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806488b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806488C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806488c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806488D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806488d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80648A80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80648a80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80648A90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80648a90() {
}

/// Stores 2 fields, starting at `+0x1A4F0`.
///
/// # Original (untabled)
/// - Address: `0x80648C70` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_1a4f0_80648c70(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x0001_A4F0, (((field_4 >> 24) & 0xF).wrapping_mul(0x3C)) as u16);
    write_u16(this + 0x0001_A4F2, (((field_4 >> 20) & 0xF).wrapping_mul(0x3C)) as u16);
    ((field_4 >> 24) & 0xF).wrapping_mul(0x3C)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80648CA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80648ca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649080() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649170() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649180() {
}

/// Writes fixed values, starting at `+0x1A4F6`.
///
/// # Original (untabled)
/// - Address: `0x80649250` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_1a4f6_80649250(this: usize) -> u32 {
    write_u8(this + 0x0001_A4F6, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x2C, 1);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649270() {
}

/// Stores 2 fields, starting at `+0x1A4EE`.
///
/// # Original (untabled)
/// - Address: `0x80649350` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_1a4ee_80649350(this: usize) -> u32 {
    let field_1a4f0 = u32::from(read_u16(this + 0x0001_A4F0));
    write_u16(this + 0x0001_A4EE, field_1a4f0 as u16);
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x2C, 0);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649370` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649370() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649440` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649440() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649450() {
}

/// Writes fixed values, starting at `+0x1A4F6`.
///
/// # Original (untabled)
/// - Address: `0x80649530` (`d_basesNP`), 32 bytes.
pub unsafe fn reset_1a4f6_80649530(this: usize) -> u32 {
    write_u8(this + 0x0001_A4F6, 1);
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x2C, 0xFFFF_FFFF);
    pointer as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649550() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806495F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806495f0() {
}

/// Returns 8.
///
/// # Original (untabled)
/// - Address: `0x80649600` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8_80649600() -> u32 {
    8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649610` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649610() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649620` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649620() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80649630` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80649630() -> u32 {
    1
}

/// Returns the address of the member at `+0x38D`.
///
/// # Original (untabled)
/// - Address: `0x80649640` (`d_basesNP`), 8 bytes.
pub unsafe fn member_at_38d_80649640(arg3: u32) -> u32 {
    arg3.wrapping_add(0x38D)
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80649650` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80649650() -> u32 {
    1
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80649660` (`d_basesNP`), 352 bytes.
pub unsafe fn step_through_802dca98_80649660(arg3: u32, arg4: u32) {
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

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x806497C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_806497c0() -> u32 {
    2
}

/// Calls `0x8000D000`.
///
/// # Original (untabled)
/// - Address: `0x806497D0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000d000_806497d0(arg3: u32) -> u32 {
    let result = call1(0x8000_D000, arg3);
    result
}

/// Calls `0x8000D000`.
///
/// # Original (untabled)
/// - Address: `0x806497E0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000d000_806497e0(arg3: u32) -> u32 {
    let result = call1(0x8000_D000, arg3);
    result
}

/// Calls `0x8000AFA0`.
///
/// # Original (untabled)
/// - Address: `0x806497F0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000afa0_806497f0(arg3: u32) -> u32 {
    let result = call1(0x8000_AFA0, arg3);
    result
}

/// Calls `0x8000AFA0`.
///
/// # Original (untabled)
/// - Address: `0x80649800` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000afa0_80649800(arg3: u32) -> u32 {
    let result = call1(0x8000_AFA0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649810() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80649820` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80649820() {
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80649830` (`d_basesNP`), 1952 bytes.
pub unsafe fn step_through_8015f7c0_80649830() -> u32 {
    // The original's frame of 0x190 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 98]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_3628usize));
    let global_2 = read_u32(platform::rel(0x807E_362Cusize));
    let global_3 = read_u32(platform::rel(0x807E_3630usize));
    let global_4 = read_u32(platform::rel(0x807E_3634usize));
    let global_5 = read_u32(platform::rel(0x807E_3638usize));
    let global_6 = read_u32(platform::rel(0x807E_363Cusize));
    let global_7 = read_u32(platform::rel(0x807E_3640usize));
    let global_8 = read_u32(platform::rel(0x807E_3644usize));
    let global_9 = read_u32(platform::rel(0x807E_3648usize));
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
    method_call(platform::rel(0x8082_7D10u32), platform::rel(0x807E_3790u32), platform::rel(0x807E_3640u32), global_8, global_7, global_6, global_5, global_4);
    let local_164 = read_u32(stack + 0x15C);
    let local_168 = read_u32(stack + 0x160);
    let local_16c = read_u32(stack + 0x164);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_160 = read_u32(stack + 0x158);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    let local_154 = read_u32(stack + 0x14C);
    write_u32(platform::rel(0x8082_7D10usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7D1Cusize), local_164);
    write_u32(platform::rel(0x8082_7D20usize), local_168);
    write_u32(platform::rel(0x8082_7D24usize), local_16c);
    write_u32(platform::rel(0x8082_7D28usize), local_158);
    write_u32(platform::rel(0x8082_7D2Cusize), local_15c);
    write_u32(platform::rel(0x8082_7D30usize), local_160);
    write_u32(platform::rel(0x8082_7D34usize), local_14c);
    write_u32(platform::rel(0x8082_7D38usize), local_150);
    write_u32(platform::rel(0x8082_7D3Cusize), local_154);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7D10u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7D00u32), local_150, local_14c, local_160, local_15c, local_158);
    let global_10 = read_u32(platform::rel(0x807E_364Cusize));
    let global_11 = read_u32(platform::rel(0x807E_3650usize));
    let global_12 = read_u32(platform::rel(0x807E_3654usize));
    let global_13 = read_u32(platform::rel(0x807E_3658usize));
    let global_14 = read_u32(platform::rel(0x807E_365Cusize));
    let global_15 = read_u32(platform::rel(0x807E_3660usize));
    let global_16 = read_u32(platform::rel(0x807E_3664usize));
    let global_17 = read_u32(platform::rel(0x807E_3668usize));
    let global_18 = read_u32(platform::rel(0x807E_366Cusize));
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
    method_call(platform::rel(0x8082_7D50u32), platform::rel(0x807E_37B0u32), platform::rel(0x807E_3664u32), global_17, global_16, global_15, global_14, global_13);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x8082_7D50usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7D5Cusize), local_140);
    write_u32(platform::rel(0x8082_7D60usize), local_144);
    write_u32(platform::rel(0x8082_7D64usize), local_148);
    write_u32(platform::rel(0x8082_7D68usize), local_134);
    write_u32(platform::rel(0x8082_7D6Cusize), local_138);
    write_u32(platform::rel(0x8082_7D70usize), local_13c);
    write_u32(platform::rel(0x8082_7D74usize), local_128);
    write_u32(platform::rel(0x8082_7D78usize), local_12c);
    write_u32(platform::rel(0x8082_7D7Cusize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7D50u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7D40u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_19 = read_u32(platform::rel(0x807E_3670usize));
    let global_20 = read_u32(platform::rel(0x807E_3674usize));
    let global_21 = read_u32(platform::rel(0x807E_3678usize));
    let global_22 = read_u32(platform::rel(0x807E_367Cusize));
    let global_23 = read_u32(platform::rel(0x807E_3680usize));
    let global_24 = read_u32(platform::rel(0x807E_3684usize));
    let global_25 = read_u32(platform::rel(0x807E_3688usize));
    let global_26 = read_u32(platform::rel(0x807E_368Cusize));
    let global_27 = read_u32(platform::rel(0x807E_3690usize));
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
    method_call(platform::rel(0x8082_7D90u32), platform::rel(0x807E_37D0u32), platform::rel(0x807E_3688u32), global_26, global_25, global_24, global_23, global_22);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8082_7D90usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7D9Cusize), local_11c);
    write_u32(platform::rel(0x8082_7DA0usize), local_120);
    write_u32(platform::rel(0x8082_7DA4usize), local_124);
    write_u32(platform::rel(0x8082_7DA8usize), local_110);
    write_u32(platform::rel(0x8082_7DACusize), local_114);
    write_u32(platform::rel(0x8082_7DB0usize), local_118);
    write_u32(platform::rel(0x8082_7DB4usize), local_104);
    write_u32(platform::rel(0x8082_7DB8usize), local_108);
    write_u32(platform::rel(0x8082_7DBCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7D90u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7D80u32), local_108, local_104, local_118, local_114, local_110);
    let global_28 = read_u32(platform::rel(0x807E_3694usize));
    let global_29 = read_u32(platform::rel(0x807E_3698usize));
    let global_30 = read_u32(platform::rel(0x807E_369Cusize));
    let global_31 = read_u32(platform::rel(0x807E_36A0usize));
    let global_32 = read_u32(platform::rel(0x807E_36A4usize));
    let global_33 = read_u32(platform::rel(0x807E_36A8usize));
    let global_34 = read_u32(platform::rel(0x807E_36ACusize));
    let global_35 = read_u32(platform::rel(0x807E_36B0usize));
    let global_36 = read_u32(platform::rel(0x807E_36B4usize));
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
    method_call(platform::rel(0x8082_7DD0u32), platform::rel(0x807E_37F4u32), platform::rel(0x807E_36ACu32), global_35, global_34, global_33, global_32, global_31);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_7DD0usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7DDCusize), local_f8);
    write_u32(platform::rel(0x8082_7DE0usize), local_fc);
    write_u32(platform::rel(0x8082_7DE4usize), local_100);
    write_u32(platform::rel(0x8082_7DE8usize), local_ec);
    write_u32(platform::rel(0x8082_7DECusize), local_f0);
    write_u32(platform::rel(0x8082_7DF0usize), local_f4);
    write_u32(platform::rel(0x8082_7DF4usize), local_e0);
    write_u32(platform::rel(0x8082_7DF8usize), local_e4);
    write_u32(platform::rel(0x8082_7DFCusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7DD0u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7DC0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_37 = read_u32(platform::rel(0x807E_36B8usize));
    let global_38 = read_u32(platform::rel(0x807E_36BCusize));
    let global_39 = read_u32(platform::rel(0x807E_36C0usize));
    let global_40 = read_u32(platform::rel(0x807E_36C4usize));
    let global_41 = read_u32(platform::rel(0x807E_36C8usize));
    let global_42 = read_u32(platform::rel(0x807E_36CCusize));
    let global_43 = read_u32(platform::rel(0x807E_36D0usize));
    let global_44 = read_u32(platform::rel(0x807E_36D4usize));
    let global_45 = read_u32(platform::rel(0x807E_36D8usize));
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
    method_call(platform::rel(0x8082_7E10u32), platform::rel(0x807E_381Cu32), platform::rel(0x807E_36D0u32), global_44, global_43, global_42, global_41, global_40);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_7E10usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7E1Cusize), local_d4);
    write_u32(platform::rel(0x8082_7E20usize), local_d8);
    write_u32(platform::rel(0x8082_7E24usize), local_dc);
    write_u32(platform::rel(0x8082_7E28usize), local_c8);
    write_u32(platform::rel(0x8082_7E2Cusize), local_cc);
    write_u32(platform::rel(0x8082_7E30usize), local_d0);
    write_u32(platform::rel(0x8082_7E34usize), local_bc);
    write_u32(platform::rel(0x8082_7E38usize), local_c0);
    write_u32(platform::rel(0x8082_7E3Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7E10u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7E00u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_46 = read_u32(platform::rel(0x807E_36DCusize));
    let global_47 = read_u32(platform::rel(0x807E_36E0usize));
    let global_48 = read_u32(platform::rel(0x807E_36E4usize));
    let global_49 = read_u32(platform::rel(0x807E_36E8usize));
    let global_50 = read_u32(platform::rel(0x807E_36ECusize));
    let global_51 = read_u32(platform::rel(0x807E_36F0usize));
    let global_52 = read_u32(platform::rel(0x807E_36F4usize));
    let global_53 = read_u32(platform::rel(0x807E_36F8usize));
    let global_54 = read_u32(platform::rel(0x807E_36FCusize));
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
    method_call(platform::rel(0x8082_7E50u32), platform::rel(0x807E_384Cu32), platform::rel(0x807E_36F4u32), global_53, global_52, global_51, global_50, global_49);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_7E50usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7E5Cusize), local_b0);
    write_u32(platform::rel(0x8082_7E60usize), local_b4);
    write_u32(platform::rel(0x8082_7E64usize), local_b8);
    write_u32(platform::rel(0x8082_7E68usize), local_a4);
    write_u32(platform::rel(0x8082_7E6Cusize), local_a8);
    write_u32(platform::rel(0x8082_7E70usize), local_ac);
    write_u32(platform::rel(0x8082_7E74usize), local_98);
    write_u32(platform::rel(0x8082_7E78usize), local_9c);
    write_u32(platform::rel(0x8082_7E7Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7E50u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7E40u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_55 = read_u32(platform::rel(0x807E_3700usize));
    let global_56 = read_u32(platform::rel(0x807E_3704usize));
    let global_57 = read_u32(platform::rel(0x807E_3708usize));
    let global_58 = read_u32(platform::rel(0x807E_370Cusize));
    let global_59 = read_u32(platform::rel(0x807E_3710usize));
    let global_60 = read_u32(platform::rel(0x807E_3714usize));
    let global_61 = read_u32(platform::rel(0x807E_3718usize));
    let global_62 = read_u32(platform::rel(0x807E_371Cusize));
    let global_63 = read_u32(platform::rel(0x807E_3720usize));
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
    method_call(platform::rel(0x8082_7E90u32), platform::rel(0x807E_387Cu32), platform::rel(0x807E_3718u32), global_62, global_61, global_60, global_59, global_58);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_7E90usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7E9Cusize), local_8c);
    write_u32(platform::rel(0x8082_7EA0usize), local_90);
    write_u32(platform::rel(0x8082_7EA4usize), local_94);
    write_u32(platform::rel(0x8082_7EA8usize), local_80);
    write_u32(platform::rel(0x8082_7EACusize), local_84);
    write_u32(platform::rel(0x8082_7EB0usize), local_88);
    write_u32(platform::rel(0x8082_7EB4usize), local_74);
    write_u32(platform::rel(0x8082_7EB8usize), local_78);
    write_u32(platform::rel(0x8082_7EBCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7E90u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7E80u32), local_78, local_74, local_88, local_84, local_80);
    let global_64 = read_u32(platform::rel(0x807E_3724usize));
    let global_65 = read_u32(platform::rel(0x807E_3728usize));
    let global_66 = read_u32(platform::rel(0x807E_372Cusize));
    let global_67 = read_u32(platform::rel(0x807E_3730usize));
    let global_68 = read_u32(platform::rel(0x807E_3734usize));
    let global_69 = read_u32(platform::rel(0x807E_3738usize));
    let global_70 = read_u32(platform::rel(0x807E_373Cusize));
    let global_71 = read_u32(platform::rel(0x807E_3740usize));
    let global_72 = read_u32(platform::rel(0x807E_3744usize));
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
    method_call(platform::rel(0x8082_7ED0u32), platform::rel(0x807E_38A8u32), platform::rel(0x807E_373Cu32), global_71, global_70, global_69, global_68, global_67);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_7ED0usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7EDCusize), local_68);
    write_u32(platform::rel(0x8082_7EE0usize), local_6c);
    write_u32(platform::rel(0x8082_7EE4usize), local_70);
    write_u32(platform::rel(0x8082_7EE8usize), local_5c);
    write_u32(platform::rel(0x8082_7EECusize), local_60);
    write_u32(platform::rel(0x8082_7EF0usize), local_64);
    write_u32(platform::rel(0x8082_7EF4usize), local_50);
    write_u32(platform::rel(0x8082_7EF8usize), local_54);
    write_u32(platform::rel(0x8082_7EFCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7ED0u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7EC0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_73 = read_u32(platform::rel(0x807E_3748usize));
    let global_74 = read_u32(platform::rel(0x807E_374Cusize));
    let global_75 = read_u32(platform::rel(0x807E_3750usize));
    let global_76 = read_u32(platform::rel(0x807E_3754usize));
    let global_77 = read_u32(platform::rel(0x807E_3758usize));
    let global_78 = read_u32(platform::rel(0x807E_375Cusize));
    let global_79 = read_u32(platform::rel(0x807E_3760usize));
    let global_80 = read_u32(platform::rel(0x807E_3764usize));
    let global_81 = read_u32(platform::rel(0x807E_3768usize));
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
    method_call(platform::rel(0x8082_7F10u32), platform::rel(0x807E_38D8u32), platform::rel(0x807E_3760u32), global_80, global_79, global_78, global_77, global_76);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_7F10usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7F1Cusize), local_44);
    write_u32(platform::rel(0x8082_7F20usize), local_48);
    write_u32(platform::rel(0x8082_7F24usize), local_4c);
    write_u32(platform::rel(0x8082_7F28usize), local_38);
    write_u32(platform::rel(0x8082_7F2Cusize), local_3c);
    write_u32(platform::rel(0x8082_7F30usize), local_40);
    write_u32(platform::rel(0x8082_7F34usize), local_2c);
    write_u32(platform::rel(0x8082_7F38usize), local_30);
    write_u32(platform::rel(0x8082_7F3Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7F10u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7F00u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_82 = read_u32(platform::rel(0x807E_376Cusize));
    let global_83 = read_u32(platform::rel(0x807E_3770usize));
    let global_84 = read_u32(platform::rel(0x807E_3774usize));
    let global_85 = read_u32(platform::rel(0x807E_3778usize));
    let global_86 = read_u32(platform::rel(0x807E_377Cusize));
    let global_87 = read_u32(platform::rel(0x807E_3780usize));
    let global_88 = read_u32(platform::rel(0x807E_3784usize));
    let global_89 = read_u32(platform::rel(0x807E_3788usize));
    let global_90 = read_u32(platform::rel(0x807E_378Cusize));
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
    method_call(platform::rel(0x8082_7F50u32), platform::rel(0x807E_3908u32), platform::rel(0x807E_3784u32), global_89, global_88, global_87, global_86, global_85);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_7F50usize), platform::rel(0x807E_3938u32));
    write_u32(platform::rel(0x8082_7F5Cusize), local_20);
    write_u32(platform::rel(0x8082_7F60usize), local_24);
    write_u32(platform::rel(0x8082_7F64usize), local_28);
    write_u32(platform::rel(0x8082_7F68usize), local_14);
    write_u32(platform::rel(0x8082_7F6Cusize), local_18);
    write_u32(platform::rel(0x8082_7F70usize), local_1c);
    write_u32(platform::rel(0x8082_7F74usize), global_82);
    write_u32(platform::rel(0x8082_7F78usize), local_c);
    write_u32(platform::rel(0x8082_7F7Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x8082_7F50u32), platform::rel(0x8064_9FD0u32), platform::rel(0x8082_7F40u32), local_c, global_82, local_1c, local_18, local_14);
    result_20
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064A030` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8064a030(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8064A0C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8064a0c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064A3B0` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_8064a9e0_8064a3b0(this: usize) -> u32 {
    let field_764 = read_u32(this + 0x764);
    if field_764 != 0 {
        write_u32(this + 0x764, field_764.wrapping_sub(1));
    }
    let field_770 = read_u32(this + 0x770);
    if field_770 != 0 {
        write_u32(this + 0x770, field_770.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_770);
    call1(platform::rel(0x8064_A9E0usize), this as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(platform::rel(0x8064_A5F0usize), this as u32);
    call1(0x8002_17B0, this as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x28) as usize;
    let result_6 = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result_6 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_7 = call2(method_3, result_6, platform::rel(0x8082_7F90u32));
    if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8064A480` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_10_8064a480(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8064A4A0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_28_8064a4a0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8064A4C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8064a4c0(this: usize) -> u32 {
    let object_6c0 = read_u32(this + 0x6C0) as usize;
    let method = read_u32(object_6c0 + 0x14) as usize;
    call1(method, (this + 0x6C0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AC10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ac10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AC20` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_8064ac20() {
}

/// Calls `0x8064A8E0`.
///
/// # Original (untabled)
/// - Address: `0x8064AC30` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8064a8e0_8064ac30(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8064_A8E0usize), arg3);
    result
}

/// Writes fixed values, starting at `+0x764`.
///
/// # Original (untabled)
/// - Address: `0x8064AC40` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_764_8064ac40(this: usize) {
    write_u32(this + 0x764, 0x3C);
}

/// Writes fixed values, starting at `+0x740`.
///
/// # Original (untabled)
/// - Address: `0x8064AC50` (`d_basesNP`), 52 bytes.
pub unsafe fn reset_740_8064ac50(this: usize) {
    write_u32(this + 0x740, 0x8002_0BF0);
    write_u32(this + 0x744, 0x8002_0E70);
    write_u32(this + 0x748, 0x8002_1010);
    write_u32(this + 0x574, 0x8002_0BF0);
    write_u32(this + 0x578, 0x8002_0E70);
    write_u32(this + 0x57C, 0x8002_1010);
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8064AD00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8064ad00() -> u32 {
    0
}
