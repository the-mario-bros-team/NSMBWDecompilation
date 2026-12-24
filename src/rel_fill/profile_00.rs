//! `d_profileNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, read_u32, read_u8, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80500290` (`d_profileNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_80500290(arg3: u32, arg4: u32) {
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
/// - Address: `0x80500300` (`d_profileNP`), 148 bytes.
pub unsafe fn step_through_805003a0_80500300(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    let chosen: u32;
    if field_208 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8050_03A0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
            write_u8(this + 0x208, 1);
            write_u8(this + 0x209, 0);
            write_u32(this + 0x20C, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80500460` (`d_profileNP`), 268 bytes.
pub unsafe fn step_through_800c92f0_80500460(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    if field_208 != 0 {
        let field_209 = u32::from(read_u8(this + 0x209));
        if field_209 != 0 {
            let field_20c = read_u32(this + 0x20C);
            if field_20c == 1 {
                call3(0x800C_92F0, (this + 0x70) as u32, 0, 0);
                write_u32(this + 0x20C, 2);
                call1(0x800C_9560, (this + 0x70) as u32);
                let object_78 = read_u32(this + 0x78) as usize;
                let method = read_u32(object_78 + 0x10) as usize;
                call1(method, (this + 0x70) as u32);
                return 1;
            }
            if field_20c == 2 {
                let result_4 = call2(0x800C_9610, (this + 0x70) as u32, 0);
                if result_4 == 0 {
                    call2(0x800C_9380, (this + 0x70) as u32, 1);
                    write_u32(this + 0x20C, 3);
                    call1(0x800C_9560, (this + 0x70) as u32);
                    let object_78_2 = read_u32(this + 0x78) as usize;
                    let method_2 = read_u32(object_78_2 + 0x10) as usize;
                    call1(method_2, (this + 0x70) as u32);
                    return 1;
                }
                call1(0x800C_9560, (this + 0x70) as u32);
                let object_78_3 = read_u32(this + 0x78) as usize;
                let method_3 = read_u32(object_78_3 + 0x10) as usize;
                call1(method_3, (this + 0x70) as u32);
                return 1;
            }
            if field_20c == 4 {
                let global = read_u32(0x8042_A488);
                call3(0x8019_5380, global, 0x85, 1);
                call2(0x800C_9490, (this + 0x70) as u32, 0);
                call2(0x800C_9490, (this + 0x70) as u32, 1);
                call3(0x800C_92F0, (this + 0x70) as u32, 2, 0);
                write_u32(this + 0x20C, 0);
                call1(0x800C_9560, (this + 0x70) as u32);
                let object_78_4 = read_u32(this + 0x78) as usize;
                let method_4 = read_u32(object_78_4 + 0x10) as usize;
                call1(method_4, (this + 0x70) as u32);
                return 1;
            }
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78_5 = read_u32(this + 0x78) as usize;
            let method_5 = read_u32(object_78_5 + 0x10) as usize;
            call1(method_5, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80500570` (`d_profileNP`), 64 bytes.
pub unsafe fn call_80006ea0_80500570(this: usize) -> u32 {
    let field_208 = u32::from(read_u8(this + 0x208));
    if field_208 != 0 {
        let field_209 = u32::from(read_u8(this + 0x209));
        if field_209 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x805005B0` (`d_profileNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_805005b0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x805005C0` (`d_profileNP`), 48 bytes.
pub unsafe fn create_805005c0() -> u32 {
    let result = call1(0x8016_28C0, 0x29C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8050_05F0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80500930` (`d_profileNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80500930(arg3: u32, arg4: u32) {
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

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x805009C0` (`d_profileNP`), 388 bytes.
pub unsafe fn step_through_800c8cb0_805009c0(this: usize) -> u32 {
    let field_294 = u32::from(read_u8(this + 0x294));
    let chosen: u32;
    if field_294 != 0 {
        chosen = 1;
    } else {
        let result = call3(0x800C_8CB0, (this + 0x70) as u32, platform::rel(0x8050_3350u32), 0);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x14) as usize;
            call3(method, (this + 0x70) as u32, platform::rel(0x8050_336Cu32), 0);
            call3(0x800C_8FB0, (this + 0x70) as u32, platform::rel(0x8050_3108u32), 0xA);
            call4(0x800C_90F0, (this + 0x70) as u32, platform::rel(0x8050_3190u32), platform::rel(0x8050_20C8u32), 0x17);
            call5(0x800C_8F20, (this + 0x70) as u32, platform::rel(0x8050_3228u32), platform::rel(0x8050_2128u32), 0, 4);
            write_u8(this + 0x7C, 0x8F);
            let result_6 = call1(0x8000_7220, (this + 0x70) as u32);
            write_u32(this + 0x244, result_6);
            call4(0x800C_8E40, (this + 0x70) as u32, platform::rel(0x8050_3268u32), (this + 0x248) as u32, 3);
            call4(0x800C_8EB0, (this + 0x70) as u32, platform::rel(0x8050_3300u32), (this + 0x254) as u32, 0xA);
            call4(0x800C_8D60, (this + 0x70) as u32, platform::rel(0x8050_3348u32), (this + 0x27C) as u32, 2);
            write_u8(this + 0x295, 0);
            let object_244 = read_u32(this + 0x244) as usize;
            write_u8(this + 0x294, 1);
            write_u8(this + 0x298, 0);
            write_u32(this + 0x290, 0);
            write_u8(this + 0x299, 0);
            write_u8(this + 0x29A, 0);
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            call3(0x800C_9500, (this + 0x70) as u32, object_244 as u32, 0);
            call3(0x800C_93D0, (this + 0x70) as u32, 0x14, 0);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78_2 = read_u32(this + 0x78) as usize;
            let method_2 = read_u32(object_78_2 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80500B50` (`d_profileNP`), 148 bytes.
pub unsafe fn step_through_800c9560_80500b50(this: usize) -> u32 {
    let field_294 = u32::from(read_u8(this + 0x294));
    if field_294 != 0 {
        let field_295 = u32::from(read_u8(this + 0x295));
        if field_295 == 0 {
            let field_29a = u32::from(read_u8(this + 0x29A));
            if field_29a != 0 {
                let object_78 = read_u32(this + 0x78) as usize;
                let method = read_u32(object_78 + 0x10) as usize;
                call1(method, (this + 0x70) as u32);
            }
            return 1;
        }
        let object_208 = read_u32(this + 0x208) as usize;
        let method_2 = read_u32(object_208 + 0x10) as usize;
        call1(method_2, (this + 0x208) as u32);
        call1(0x800C_9560, (this + 0x70) as u32);
        let object_78_2 = read_u32(this + 0x78) as usize;
        let method_3 = read_u32(object_78_2 + 0x10) as usize;
        call1(method_3, (this + 0x70) as u32);
    } else {
        let field_29a_2 = u32::from(read_u8(this + 0x29A));
        if field_29a_2 != 0 {
            let object_78_3 = read_u32(this + 0x78) as usize;
            let method_4 = read_u32(object_78_3 + 0x10) as usize;
            call1(method_4, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80500BF0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_10_80500bf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80500C00` (`d_profileNP`), 88 bytes.
pub unsafe fn step_through_80006ea0_80500c00(this: usize) -> u32 {
    let field_294 = u32::from(read_u8(this + 0x294));
    if field_294 != 0 {
        let field_295 = u32::from(read_u8(this + 0x295));
        if field_295 == 0 {
            let field_29a = u32::from(read_u8(this + 0x29A));
            if field_29a != 0 {
                call1(0x8000_6EA0, (this + 0x70) as u32);
            }
            return 1;
        }
        call1(0x8000_6EA0, (this + 0x70) as u32);
    } else {
        let field_29a_2 = u32::from(read_u8(this + 0x29A));
        if field_29a_2 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80500C60` (`d_profileNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80500c60(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Stores to `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80500FE0` (`d_profileNP`), 32 bytes.
pub unsafe fn set_bb_80500fe0(this: usize) -> u32 {
    let field_29a = u32::from(read_u8(this + 0x29A));
    if field_29a != 0 {
        return this as u32;
    }
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    object_244 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80501000` (`d_profileNP`), 44 bytes.
pub unsafe fn call_slot_18_80501000(this: usize) -> u32 {
    write_u8(this + 0x295, 1);
    write_u8(this + 0x297, 0);
    write_u8(this + 0x298, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8050_3958u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80501030` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_18_80501030(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80501040` (`d_profileNP`), 4 bytes.
pub unsafe fn do_nothing_80501040() {
}

/// Writes fixed values, starting at `+0x297`.
///
/// # Original (untabled)
/// - Address: `0x805011C0` (`d_profileNP`), 16 bytes.
pub unsafe fn reset_297_805011c0(this: usize) {
    write_u8(this + 0x297, 0);
    write_u8(this + 0x29A, 0);
}

/// Writes fixed values, starting at `+0x288`.
///
/// # Original (untabled)
/// - Address: `0x80501290` (`d_profileNP`), 20 bytes.
pub unsafe fn reset_288_80501290(this: usize) {
    write_u32(this + 0x288, 0xFFFF_FFFF);
    write_u8(this + 0x297, 0);
}

/// Writes fixed values, starting at `+0x297`.
///
/// # Original (untabled)
/// - Address: `0x80501380` (`d_profileNP`), 12 bytes.
pub unsafe fn reset_297_80501380(this: usize) {
    write_u8(this + 0x297, 0);
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x80501520` (`d_profileNP`), 16 bytes.
pub unsafe fn call_8010c780_80501520() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Writes fixed values, starting at `+0x297`.
///
/// # Original (untabled)
/// - Address: `0x80501650` (`d_profileNP`), 12 bytes.
pub unsafe fn reset_297_80501650(this: usize) {
    write_u8(this + 0x297, 0);
}

/// Writes fixed values, starting at `+0x297`.
///
/// # Original (untabled)
/// - Address: `0x80501760` (`d_profileNP`), 12 bytes.
pub unsafe fn reset_297_80501760(this: usize) {
    write_u8(this + 0x297, 0);
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x80501770` (`d_profileNP`), 12 bytes.
pub unsafe fn reset_296_80501770(this: usize) {
    write_u8(this + 0x296, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80501780` (`d_profileNP`), 4 bytes.
pub unsafe fn do_nothing_80501780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80501790` (`d_profileNP`), 4 bytes.
pub unsafe fn do_nothing_80501790() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x805017A0` (`d_profileNP`), 8 bytes.
pub unsafe fn return_1_805017a0() -> u32 {
    1
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x805017B0` (`d_profileNP`), 96 bytes.
pub unsafe fn call_slot_c_805017b0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80501810` (`d_profileNP`), 12 bytes.
pub unsafe fn reset_0_80501810(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80501820` (`d_profileNP`), 28 bytes.
pub unsafe fn call_slot_28_80501820(this: usize) -> u32 {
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
/// - Address: `0x80501840` (`d_profileNP`), 28 bytes.
pub unsafe fn call_slot_2c_80501840(this: usize) -> u32 {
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
/// - Address: `0x80501860` (`d_profileNP`), 28 bytes.
pub unsafe fn call_slot_30_80501860(this: usize) -> u32 {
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
/// - Address: `0x80501880` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_c_80501880(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80501890` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_14_80501890(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x805018A0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_1c_805018a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x805018B0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_20_805018b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x805018C0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_24_805018c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x805018D0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_28_805018d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x805018E0` (`d_profileNP`), 16 bytes.
pub unsafe fn call_slot_2c_805018e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x805018F0` (`d_profileNP`), 48 bytes.
pub unsafe fn call_slot_0_805018f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80502010` (`d_profileNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80502010(this: usize, arg4: u32) -> u32 {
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
