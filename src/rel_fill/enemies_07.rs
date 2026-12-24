//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0C320` (`d_enemiesNP`), 416 bytes.
pub unsafe fn step_through_8016c890_80b0c320(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_9a8 = read_f32(this + 0x9A8);
    let field_9a4 = read_f32(this + 0x9A4);
    let field_9a0 = read_f32(this + 0x9A0);
    write_f32(stack + 0x1C, field_9a0);
    write_f32(stack + 0x20, field_9a4);
    write_f32(stack + 0x24, field_9a8);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack + 0x10, field_dc);
    write_f32(stack + 0x14, field_e0);
    write_f32(stack + 0x18, field_e4);
    let field_9d0 = read_u32(this + 0x9D0);
    if field_9d0 == 1 {
        let global = read_f32(platform::rel(0x80B3_1E4Cusize));
        write_f32(stack + 0x10, global);
        write_f32(stack + 0x14, global);
        write_f32(stack + 0x18, global);
    }
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B6_7F48u32), 0, (stack + 0x1C) as u32, 0, (stack + 0x10) as u32, field_e0, field_dc);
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
    let global_2 = read_f32(0x8042_CC88);
    let global_3 = read_u32(0x8042_A050);
    let global_4 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_3, this as u32, result_5, field_0, global_2, global_4);
    if field_0 != 0xFFFF_FFFF {
        let global_5 = read_u32(0x8042_9FB0);
        call2(0x800C_EA20, global_5, field_0);
    }
    let field_9d0_2 = read_u32(this + 0x9D0);
    if field_9d0_2 == 0 {
        let global_6 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global_6, 0x1E5, (stack + 8) as u32, 0);
    } else {
        let global_7 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global_7, 0x1E6, stack as u32, 0);
    }
    call2(0x8006_4D10, this as u32, 1);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0D230` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80065660_80b0d230(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_9d0 = read_u32(this + 0x9D0);
    let chosen: u32;
    if field_9d0 == 0 {
        let result = call3(0x8006_5660, this as u32, arg4, this as u32);
        chosen = result;
    } else {
        let global = read_f32(platform::rel(0x80B3_1E48usize));
        write_f32(stack, global);
        write_f32(stack + 4, global);
        write_f32(stack + 8, global);
        let result_2 = call5(0x8016_C890, platform::rel(0x80B6_801Cu32), 0, (this + 0x988) as u32, 0, stack as u32);
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0DB40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0db40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0DC30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0dc30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0DE00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0de00() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80B0DED0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80b0ded0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80B0DF00` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80b0df00(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B0DF30` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b0df30() -> u32 {
    0
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0DF40` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_8008c260_80b0df40(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8008_C260, (this + 0x8D4) as u32, 0xFFFF_FFFF);
        if ((this + 0x7AC) as u32) != 0 {
            write_u32(this + 0x7AC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x7AC) as u32, 0x8032_9958);
            if ((this + 0x7AC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x7AC) as u32, 0);
            }
        }
        if ((this + 0x774) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x774) as u32, 0);
        }
        if ((this + 0x73C) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x73C) as u32, 0);
        }
        call2(0x8016_76A0, (this + 0x710) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x6E0) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x6B4) as u32, 0xFFFF_FFFF);
        if ((this + 0x678) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x678) as u32, 0);
        }
        if ((this + 0x640) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x640) as u32, 0);
        }
        if ((this + 0x608) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x608) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x5C8) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x588) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x548) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x528) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0E090` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80b0e090() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_82F8usize));
    let global_2 = read_u32(platform::rel(0x80B6_82FCusize));
    let global_3 = read_u32(platform::rel(0x80B6_8300usize));
    let global_4 = read_u32(platform::rel(0x80B6_8304usize));
    let global_5 = read_u32(platform::rel(0x80B6_8308usize));
    let global_6 = read_u32(platform::rel(0x80B6_830Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_8310usize));
    let global_8 = read_u32(platform::rel(0x80B6_8314usize));
    let global_9 = read_u32(platform::rel(0x80B6_8318usize));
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
    method_call(platform::rel(0x80B7_8948u32), platform::rel(0x80B6_8364u32), platform::rel(0x80B6_8310u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8948usize), platform::rel(0x80B6_83BCu32));
    write_u32(platform::rel(0x80B7_8954usize), local_68);
    write_u32(platform::rel(0x80B7_8958usize), local_6c);
    write_u32(platform::rel(0x80B7_895Cusize), local_70);
    write_u32(platform::rel(0x80B7_8960usize), local_5c);
    write_u32(platform::rel(0x80B7_8964usize), local_60);
    write_u32(platform::rel(0x80B7_8968usize), local_64);
    write_u32(platform::rel(0x80B7_896Cusize), local_50);
    write_u32(platform::rel(0x80B7_8970usize), local_54);
    write_u32(platform::rel(0x80B7_8974usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8948u32), platform::rel(0x80B0_E310u32), platform::rel(0x80B7_8938u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B6_831Cusize));
    let global_11 = read_u32(platform::rel(0x80B6_8320usize));
    let global_12 = read_u32(platform::rel(0x80B6_8324usize));
    let global_13 = read_u32(platform::rel(0x80B6_8328usize));
    let global_14 = read_u32(platform::rel(0x80B6_832Cusize));
    let global_15 = read_u32(platform::rel(0x80B6_8330usize));
    let global_16 = read_u32(platform::rel(0x80B6_8334usize));
    let global_17 = read_u32(platform::rel(0x80B6_8338usize));
    let global_18 = read_u32(platform::rel(0x80B6_833Cusize));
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
    method_call(platform::rel(0x80B7_8988u32), platform::rel(0x80B6_8380u32), platform::rel(0x80B6_8334u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8988usize), platform::rel(0x80B6_83BCu32));
    write_u32(platform::rel(0x80B7_8994usize), local_44);
    write_u32(platform::rel(0x80B7_8998usize), local_48);
    write_u32(platform::rel(0x80B7_899Cusize), local_4c);
    write_u32(platform::rel(0x80B7_89A0usize), local_38);
    write_u32(platform::rel(0x80B7_89A4usize), local_3c);
    write_u32(platform::rel(0x80B7_89A8usize), local_40);
    write_u32(platform::rel(0x80B7_89ACusize), local_2c);
    write_u32(platform::rel(0x80B7_89B0usize), local_30);
    write_u32(platform::rel(0x80B7_89B4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8988u32), platform::rel(0x80B0_E310u32), platform::rel(0x80B7_8978u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B6_8340usize));
    let global_20 = read_u32(platform::rel(0x80B6_8344usize));
    let global_21 = read_u32(platform::rel(0x80B6_8348usize));
    let global_22 = read_u32(platform::rel(0x80B6_834Cusize));
    let global_23 = read_u32(platform::rel(0x80B6_8350usize));
    let global_24 = read_u32(platform::rel(0x80B6_8354usize));
    let global_25 = read_u32(platform::rel(0x80B6_8358usize));
    let global_26 = read_u32(platform::rel(0x80B6_835Cusize));
    let global_27 = read_u32(platform::rel(0x80B6_8360usize));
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
    method_call(platform::rel(0x80B7_89C8u32), platform::rel(0x80B6_839Cu32), platform::rel(0x80B6_8358u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_89C8usize), platform::rel(0x80B6_83BCu32));
    write_u32(platform::rel(0x80B7_89D4usize), local_20);
    write_u32(platform::rel(0x80B7_89D8usize), local_24);
    write_u32(platform::rel(0x80B7_89DCusize), local_28);
    write_u32(platform::rel(0x80B7_89E0usize), local_14);
    write_u32(platform::rel(0x80B7_89E4usize), local_18);
    write_u32(platform::rel(0x80B7_89E8usize), local_1c);
    write_u32(platform::rel(0x80B7_89ECusize), global_19);
    write_u32(platform::rel(0x80B7_89F0usize), local_c);
    write_u32(platform::rel(0x80B7_89F4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_89C8u32), platform::rel(0x80B0_E310u32), platform::rel(0x80B7_89B8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0E370` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b0e370(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B0E400` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b0e400(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0E520` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_80b0e5e0_80b0e520(this: usize) -> u32 {
    call1(platform::rel(0x80B0_E5E0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_1F30usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_2 as u8);
    let field_7fbd3e5c = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_1F0Cu32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_1EF4u32), platform::rel(0x80B3_1EE8u32), platform::rel(0x80B3_1F00u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_8A08u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0E6D0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b0e780_80b0e6d0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80B0_E780usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B0E730` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b0e730(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0E760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0e760() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B0E770` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b0e770() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0E960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0e960() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0EAA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0eaa0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0EB20` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80b0eb20(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0EBB0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80b0ebb0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_86E0usize));
    let global_2 = read_u32(platform::rel(0x80B6_86E4usize));
    let global_3 = read_u32(platform::rel(0x80B6_86E8usize));
    let global_4 = read_u32(platform::rel(0x80B6_86ECusize));
    let global_5 = read_u32(platform::rel(0x80B6_86F0usize));
    let global_6 = read_u32(platform::rel(0x80B6_86F4usize));
    let global_7 = read_u32(platform::rel(0x80B6_86F8usize));
    let global_8 = read_u32(platform::rel(0x80B6_86FCusize));
    let global_9 = read_u32(platform::rel(0x80B6_8700usize));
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
    method_call(platform::rel(0x80B7_8A08u32), platform::rel(0x80B6_8728u32), platform::rel(0x80B6_86F8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8A08usize), platform::rel(0x80B6_8768u32));
    write_u32(platform::rel(0x80B7_8A14usize), local_44);
    write_u32(platform::rel(0x80B7_8A18usize), local_48);
    write_u32(platform::rel(0x80B7_8A1Cusize), local_4c);
    write_u32(platform::rel(0x80B7_8A20usize), local_38);
    write_u32(platform::rel(0x80B7_8A24usize), local_3c);
    write_u32(platform::rel(0x80B7_8A28usize), local_40);
    write_u32(platform::rel(0x80B7_8A2Cusize), local_2c);
    write_u32(platform::rel(0x80B7_8A30usize), local_30);
    write_u32(platform::rel(0x80B7_8A34usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8A08u32), platform::rel(0x80B0_ED70u32), platform::rel(0x80B7_89F8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B6_8704usize));
    let global_11 = read_u32(platform::rel(0x80B6_8708usize));
    let global_12 = read_u32(platform::rel(0x80B6_870Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_8710usize));
    let global_14 = read_u32(platform::rel(0x80B6_8714usize));
    let global_15 = read_u32(platform::rel(0x80B6_8718usize));
    let global_16 = read_u32(platform::rel(0x80B6_871Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_8720usize));
    let global_18 = read_u32(platform::rel(0x80B6_8724usize));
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
    method_call(platform::rel(0x80B7_8A48u32), platform::rel(0x80B6_8748u32), platform::rel(0x80B6_871Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8A48usize), platform::rel(0x80B6_8768u32));
    write_u32(platform::rel(0x80B7_8A54usize), local_20);
    write_u32(platform::rel(0x80B7_8A58usize), local_24);
    write_u32(platform::rel(0x80B7_8A5Cusize), local_28);
    write_u32(platform::rel(0x80B7_8A60usize), local_14);
    write_u32(platform::rel(0x80B7_8A64usize), local_18);
    write_u32(platform::rel(0x80B7_8A68usize), local_1c);
    write_u32(platform::rel(0x80B7_8A6Cusize), global_10);
    write_u32(platform::rel(0x80B7_8A70usize), local_c);
    write_u32(platform::rel(0x80B7_8A74usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_8A48u32), platform::rel(0x80B0_ED70u32), platform::rel(0x80B7_8A38u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0EDD0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b0edd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B0EE60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b0ee60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0EFD0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_80b0f5a0_80b0efd0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, ((field_4 >> 28) ^ 1) as u8);
    call1(platform::rel(0x80B0_F5A0usize), this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_1F80usize));
    let global_2 = read_f32(platform::rel(0x80B3_1F84usize));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_1F5Cu32), global);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_8A88u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F090` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_80064f50_80b0f090(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x1C) as usize;
        call1(method, (this + 0x544) as u32);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B0F100` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_slot_14_80b0f100(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80B0F4A0`.
///
/// # Original (untabled)
/// - Address: `0x80B0F130` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b0f4a0_80b0f130(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B0_F4A0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F140` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_800964a0_80b0f140(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_5f4 = read_u32(this + 0x5F4);
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if field_5f4 == 0 {
        let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        if result != 0 {
            if result == 2 {
                let chosen_2: u32;
                if 0 != 0 {
                    let object_60 = read_u32(object_4 + 0x60) as usize;
                    let method_2 = read_u32(object_60 + 0x3F4) as usize;
                    let result_2 = call3(method_2, object_4 as u32, this as u32, 0);
                    chosen_2 = result_2;
                } else {
                    chosen_2 = result;
                }
                return chosen_2;
            }
            let field_ec = read_f32(this + 0xEC);
            let field_e8 = read_f32(this + 0xE8);
            write_f32(stack, field_e8);
            write_f32(stack + 4, field_ec);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
            let result_3 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8);
            let chosen_3: u32;
            if 0 != 0 {
                let object_60_2 = read_u32(object_4 + 0x60) as usize;
                let method = read_u32(object_60_2 + 0x3F4) as usize;
                let result_4 = call3(method, object_4 as u32, this as u32, 0);
                chosen_3 = result_4;
            } else {
                chosen_3 = result_3;
            }
            return chosen_3;
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    let chosen_4: u32;
    if 1 != 0 {
        let object_60_3 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x3F4) as usize;
        let result_5 = call3(method_3, object_4 as u32, this as u32, 0);
        chosen_4 = result_5;
    } else {
        chosen_4 = chosen;
    }
    chosen_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F210` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_800964a0_80b0f210(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_5f4 = read_u32(this + 0x5F4);
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if field_5f4 == 0 {
        let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        if result == 1 {
            let result_2 = call2(0x800A_0FB0, this as u32, object_4 as u32);
            let chosen_2: u32;
            if 0 != 0 {
                let object_60 = read_u32(object_4 + 0x60) as usize;
                let method_2 = read_u32(object_60 + 0x3F4) as usize;
                let result_3 = call3(method_2, object_4 as u32, this as u32, 0);
                chosen_2 = result_3;
            } else {
                chosen_2 = result_2;
            }
            return chosen_2;
        }
        chosen = result;
    } else {
        chosen = this as u32;
    }
    let chosen_3: u32;
    if 1 != 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        let result_4 = call3(method, object_4 as u32, this as u32, 0);
        chosen_3 = result_4;
    } else {
        chosen_3 = chosen;
    }
    chosen_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F2B0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_800a0150_80b0f2b0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_5f4 = read_u32(this + 0x5F4);
    if field_5f4 == 0 {
        call4(0x800A_0150, this as u32, arg4, arg5 as u32, this as u32);
    } else {
        let object_4 = read_u32(arg5 + 4) as usize;
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call4(method, object_4 as u32, this as u32, 0, this as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F310` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_800a02d0_80b0f310(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_5f4 = read_u32(this + 0x5F4);
    if field_5f4 == 0 {
        call4(0x800A_02D0, this as u32, arg4, arg5 as u32, this as u32);
    } else {
        let object_4 = read_u32(arg5 + 4) as usize;
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call4(method, object_4 as u32, this as u32, 0, this as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0F370` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_800b8700_80b0f370(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_1F8Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_1F88usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x18, field_ac);
    let global_3 = read_f32(platform::rel(0x80B3_1F80usize));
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
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x20, field_b4);
    write_f32(stack + 0xC, global);
    write_f32(stack + 0x10, global);
    write_f32(stack + 0x14, global);
    write_u32(stack + 0x24, 0);
    write_f32(stack + 0x28, field_ac);
    write_f32(stack + 0x2C, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x30, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x3C, global);
    write_f32(stack + 0x40, global_3);
    write_f32(stack + 0x44, global_3);
    write_f32(stack + 0x48, global_3);
    write_f32(stack + 0x4C, global_3);
    write_f32(stack + 0x50, global_3);
    write_f32(stack + 0x54, global_3);
    write_f32(stack + 0x58, global_3);
    write_f32(stack + 0x5C, global_3);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, platform::rel(0x80B3_1F48u32), global, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, field_b4);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80168FE0`.
///
/// # Original (untabled)
/// - Address: `0x80B0F490` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80168fe0_80b0f490(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_1F90usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x584), global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B0F7F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b0f7f0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0FAE0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80b0fae0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_8B38usize));
    let global_2 = read_u32(platform::rel(0x80B6_8B44usize));
    let global_3 = read_u32(platform::rel(0x80B6_8B3Cusize));
    let global_4 = read_u32(platform::rel(0x80B6_8B40usize));
    let global_5 = read_u32(platform::rel(0x80B6_8B48usize));
    let global_6 = read_u32(platform::rel(0x80B6_8B4Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_8B50usize));
    let global_8 = read_u32(platform::rel(0x80B6_8B54usize));
    let global_9 = read_u32(platform::rel(0x80B6_8B58usize));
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
    method_call(platform::rel(0x80B7_8A88u32), platform::rel(0x80B6_8B5Cu32), platform::rel(0x80B6_8B50u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8A88usize), platform::rel(0x80B6_8B7Cu32));
    write_u32(platform::rel(0x80B7_8A94usize), local_20);
    write_u32(platform::rel(0x80B7_8A98usize), local_24);
    write_u32(platform::rel(0x80B7_8A9Cusize), local_28);
    write_u32(platform::rel(0x80B7_8AA0usize), local_14);
    write_u32(platform::rel(0x80B7_8AA4usize), local_18);
    write_u32(platform::rel(0x80B7_8AA8usize), local_1c);
    write_u32(platform::rel(0x80B7_8AACusize), local_8);
    write_u32(platform::rel(0x80B7_8AB0usize), local_c);
    write_u32(platform::rel(0x80B7_8AB4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_8A88u32), platform::rel(0x80B0_FBF0u32), platform::rel(0x80B7_8A78u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0FC50` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b0fc50(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B0FCE0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b0fce0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B0FE30` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_80b10b20_80b0fe30(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x5C8, (field_4 & 1) as u8);
    write_u8(this + 0x5C9, ((field_4 >> 4) & 3) as u8);
    let result = call2(platform::rel(0x80B1_0B20usize), this as u32, field_4 & 1);
    let chosen: u32;
    if result == 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        call1(platform::rel(0x80B0_FF50usize), this as u32);
        let global = read_f32(platform::rel(0x80B3_2004usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_1FCCu32));
        call1(0x8008_C330, (this + 0x148) as u32);
        call4(0x800B_86F0, (this + 0x484) as u32, 0, 1, 1);
        let global_2 = read_f32(platform::rel(0x80B3_2008usize));
        let global_3 = read_f32(platform::rel(0x80B3_200Cusize));
        write_f32(this + 0x320, global_2);
        write_f32(this + 0x324, global_2);
        write_f32(this + 0x318, global_3);
        write_f32(this + 0x31C, global_3);
        let method_call = platform::guest_fn!(platform::rel(0x80B1_0D50usize), fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let field_5c8 = u32::from(read_u8(this + 0x5C8));
        let global_4 = read_f32(platform::rel(0x80B3_2008usize));
        let field_7fbd3e5c = read_u16(((field_5c8 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
        write_u8(this + 0x348, field_5c8 as u8);
        write_u16(this + 0x102, field_7fbd3e5c as u16);
        write_f32(this + 0x7EC, global_4);
        write_u8(this + 0x36D, 2);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call4(method, this as u32, platform::rel(0x80B7_8AE8u32), field_7fbd3e5c, field_5c8);
        chosen = 1;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B10070` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b11a30_80b10070(this: usize) -> u32 {
    let method_call = platform::guest_fn!(platform::rel(0x80B1_1A30usize), fn(u32) -> f32);
    let result = method_call(this as u32);
    write_f32(this + 0x7EC, result);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B100D0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_80b10120_80b100d0(this: usize) -> u32 {
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 != 0 {
        call1(platform::rel(0x80B1_0120usize), this as u32);
    } else {
        call1(platform::rel(0x80B1_0110usize), this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B10130` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b10130() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B10140` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b10140() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B10150` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80096d00_80b10150(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    call2(0x8009_6D00, arg3, object_4 as u32);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let global = read_f32(platform::rel(0x80B3_2010usize));
    let method_2 = read_u32(object_60 + 0x3FC) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(object_4 as u32, 1, 0, 2, global, field_e8);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x6C) as usize;
    let result_3 = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result_3 as usize));
    write_u16(((arg3.wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 5);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B10240` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80b10240(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B11CE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b11ce0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B11E90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b11e90() {
}

/// Stores 2 fields, starting at `+0x5CA`.
///
/// # Original (untabled)
/// - Address: `0x80B11EA0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_5ca_80b11ea0(this: usize) {
    let field_5ca = u32::from(read_u8(this + 0x5CA));
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x5CA, (field_5ca ^ 1) as u8);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80B11F60` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_360_80b11f60(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B11F70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b11f70() {
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80B12080` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_800a7e90_80b12080(this: usize) -> u32 {
    let result = call1(0x800A_7E90, this as u32);
    write_u32(this + 0x5E8, 1);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80B120C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80b120c0(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B121F0` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_8008c380_80b121f0(this: usize) -> u32 {
    write_u8(this + 0x432, 0);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    let field_428 = read_u32(this + 0x428);
    let global = read_f32(platform::rel(0x80B3_2008usize));
    let field_430 = u32::from(read_u8(this + 0x430));
    let field_418 = read_f32(this + 0x418);
    let field_414 = read_f32(this + 0x414);
    let field_41c = read_f32(this + 0x41C);
    let field_420 = read_f32(this + 0x420);
    let field_431 = u32::from(read_u8(this + 0x431));
    write_u32(this + 0x274, 0);
    write_u8(this + 0x5CB, field_430 as u8);
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, field_418);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, field_41c);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x11C, global);
    write_f32(this + 0x114, field_420);
    write_u16(this + 0x5CC, 0);
    let chosen: u32;
    if (field_428 as i32) >= 0 {
        if (field_431 as i8 as u32) <= 3 {
            let global_2 = read_f32(0x8042_CC88);
            let global_3 = read_u32(0x8042_A050);
            let global_4 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call(global_3, this as u32, field_428, field_431 as i8 as u32, global_2, global_4, field_41c, field_420);
        } else {
            if (field_431 as i8 as u32) == 0x32 {
                let global_5 = read_f32(platform::rel(0x80B3_201Cusize));
                let global_6 = read_u32(0x8042_A050);
                let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
                method_call(global_6, this as u32, field_428, field_431 as i8 as u32, global, global_5, field_41c, field_420);
            }
        }
        let result_4 = call3(0x8006_5480, this as u32, 0x11, 0xFFFF_FFFF);
        chosen = result_4;
    } else {
        chosen = result;
    }
    let field_391 = u32::from(read_u8(this + 0x391));
    if field_391 == 1 {
        let global_7 = read_f32(platform::rel(0x80B3_2080usize));
        write_f32(this + 0xB4, global_7);
    } else {
        let global_8 = read_f32(platform::rel(0x80B3_2084usize));
        write_f32(this + 0xB4, global_8);
    }
    chosen
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80B12310` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80b12310(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B12320` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8006cde0_80b12320(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    if field_348 == field_459 {
        let field_5cc = read_u16(this + 0x5CC) as i16 as u32;
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        write_u16(this + 0x5CC, field_5cc.wrapping_add(global) as u16);
    } else {
        let field_5cc_2 = read_u16(this + 0x5CC) as i16 as u32;
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        write_u16(this + 0x5CC, field_5cc_2.wrapping_sub(global_2) as u16);
    }
    let field_459_2 = u32::from(read_u8(this + 0x459));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7f4cdf78 = read_u16(((field_459_2 << 1).wrapping_add(platform::rel(0x80B3_2088u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7f4cdf78) as u16);
    call3(0x8006_CDE0, this as u32, platform::rel(0x80B3_2088u32), field_102);
    call1(0x8009_55F0, this as u32);
    let global_3 = read_f32(platform::rel(0x80B3_2004usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, global_3);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B12460` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b12460() {
}

/// Calls `0x80168FE0`.
///
/// # Original (untabled)
/// - Address: `0x80B12530` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80168fe0_80b12530(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2008usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x584), global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B12540` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b12540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B12550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b12550() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B12560` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b12560() -> u32 {
    1
}

/// Calls `0x80097B90`.
///
/// # Original (untabled)
/// - Address: `0x80B12570` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_80097b90_80b12570(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    call2(0x8009_7B90, arg3, field_4);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80B125A0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80b125a0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B125D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b125d0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B125E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b125e0() -> u32 {
    0
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B125F0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_80b125f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x5EC), platform::rel(0x80A0_0240u32), 8, 0x40);
        call2(0x8016_A340, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B126A0` (`d_enemiesNP`), 1300 bytes.
pub unsafe fn step_through_8015f7c0_80b126a0() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_207Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_2008usize));
    let global_3 = read_f32(platform::rel(0x80B3_2098usize));
    let global_4 = read_u32(platform::rel(0x80B6_8E90usize));
    let global_5 = read_u32(platform::rel(0x80B6_8E94usize));
    let global_6 = read_u32(platform::rel(0x80B6_8E98usize));
    let global_7 = read_u32(platform::rel(0x80B6_8E9Cusize));
    let global_8 = read_u32(platform::rel(0x80B6_8EA0usize));
    let global_9 = read_u32(platform::rel(0x80B6_8EA4usize));
    let global_10 = read_u32(platform::rel(0x80B6_8EA8usize));
    let global_11 = read_u32(platform::rel(0x80B6_8EACusize));
    let global_12 = read_u32(platform::rel(0x80B6_8EB0usize));
    write_f32(platform::rel(0x80B7_8AB8usize), global);
    write_f32(platform::rel(0x80B7_8ABCusize), global_2);
    write_f32(platform::rel(0x80B7_8AC0usize), global_2);
    write_f32(platform::rel(0x80B7_8AC4usize), global);
    write_f32(platform::rel(0x80B7_8AC8usize), global_3);
    write_f32(platform::rel(0x80B7_8ACCusize), global_2);
    write_f32(platform::rel(0x80B7_8AD0usize), global_2);
    write_f32(platform::rel(0x80B7_8AD4usize), global_3);
    write_u32(stack + 0xB4, global_4);
    write_u32(stack + 0xB8, global_5);
    write_u32(stack + 0xBC, global_6);
    write_u32(stack + 0xC0, global_7);
    write_u32(stack + 0xC4, global_8);
    write_u32(stack + 0xC8, global_9);
    write_u32(stack + 0xCC, global_10);
    write_u32(stack + 0xD0, global_11);
    write_u32(stack + 0xD4, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_8AE8u32), platform::rel(0x80B6_8F68u32), platform::rel(0x80B6_8EA8u32), global_11, global_10, global_9, global_8, global_7, global_2, global);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_8AE8usize), platform::rel(0x80B6_9050u32));
    write_u32(platform::rel(0x80B7_8AF4usize), local_d4);
    write_u32(platform::rel(0x80B7_8AF8usize), local_d8);
    write_u32(platform::rel(0x80B7_8AFCusize), local_dc);
    write_u32(platform::rel(0x80B7_8B00usize), local_c8);
    write_u32(platform::rel(0x80B7_8B04usize), local_cc);
    write_u32(platform::rel(0x80B7_8B08usize), local_d0);
    write_u32(platform::rel(0x80B7_8B0Cusize), local_bc);
    write_u32(platform::rel(0x80B7_8B10usize), local_c0);
    write_u32(platform::rel(0x80B7_8B14usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8AE8u32), platform::rel(0x80B1_2BC0u32), platform::rel(0x80B7_8AD8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_13 = read_u32(platform::rel(0x80B6_8EB4usize));
    let global_14 = read_u32(platform::rel(0x80B6_8EB8usize));
    let global_15 = read_u32(platform::rel(0x80B6_8EBCusize));
    let global_16 = read_u32(platform::rel(0x80B6_8EC0usize));
    let global_17 = read_u32(platform::rel(0x80B6_8EC4usize));
    let global_18 = read_u32(platform::rel(0x80B6_8EC8usize));
    let global_19 = read_u32(platform::rel(0x80B6_8ECCusize));
    let global_20 = read_u32(platform::rel(0x80B6_8ED0usize));
    let global_21 = read_u32(platform::rel(0x80B6_8ED4usize));
    write_u32(stack + 0x90, global_13);
    write_u32(stack + 0x94, global_14);
    write_u32(stack + 0x98, global_15);
    write_u32(stack + 0x9C, global_16);
    write_u32(stack + 0xA0, global_17);
    write_u32(stack + 0xA4, global_18);
    write_u32(stack + 0xA8, global_19);
    write_u32(stack + 0xAC, global_20);
    write_u32(stack + 0xB0, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8B28u32), platform::rel(0x80B6_8F84u32), platform::rel(0x80B6_8ECCu32), global_20, global_19, global_18, global_17, global_16);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_8B28usize), platform::rel(0x80B6_9050u32));
    write_u32(platform::rel(0x80B7_8B34usize), local_b0);
    write_u32(platform::rel(0x80B7_8B38usize), local_b4);
    write_u32(platform::rel(0x80B7_8B3Cusize), local_b8);
    write_u32(platform::rel(0x80B7_8B40usize), local_a4);
    write_u32(platform::rel(0x80B7_8B44usize), local_a8);
    write_u32(platform::rel(0x80B7_8B48usize), local_ac);
    write_u32(platform::rel(0x80B7_8B4Cusize), local_98);
    write_u32(platform::rel(0x80B7_8B50usize), local_9c);
    write_u32(platform::rel(0x80B7_8B54usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8B28u32), platform::rel(0x80B1_2BC0u32), platform::rel(0x80B7_8B18u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_22 = read_u32(platform::rel(0x80B6_8ED8usize));
    let global_23 = read_u32(platform::rel(0x80B6_8EDCusize));
    let global_24 = read_u32(platform::rel(0x80B6_8EE0usize));
    let global_25 = read_u32(platform::rel(0x80B6_8EE4usize));
    let global_26 = read_u32(platform::rel(0x80B6_8EE8usize));
    let global_27 = read_u32(platform::rel(0x80B6_8EECusize));
    let global_28 = read_u32(platform::rel(0x80B6_8EF0usize));
    let global_29 = read_u32(platform::rel(0x80B6_8EF4usize));
    let global_30 = read_u32(platform::rel(0x80B6_8EF8usize));
    write_u32(stack + 0x6C, global_22);
    write_u32(stack + 0x70, global_23);
    write_u32(stack + 0x74, global_24);
    write_u32(stack + 0x78, global_25);
    write_u32(stack + 0x7C, global_26);
    write_u32(stack + 0x80, global_27);
    write_u32(stack + 0x84, global_28);
    write_u32(stack + 0x88, global_29);
    write_u32(stack + 0x8C, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8B68u32), platform::rel(0x80B6_8FA0u32), platform::rel(0x80B6_8EF0u32), global_29, global_28, global_27, global_26, global_25);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_8B68usize), platform::rel(0x80B6_9050u32));
    write_u32(platform::rel(0x80B7_8B74usize), local_8c);
    write_u32(platform::rel(0x80B7_8B78usize), local_90);
    write_u32(platform::rel(0x80B7_8B7Cusize), local_94);
    write_u32(platform::rel(0x80B7_8B80usize), local_80);
    write_u32(platform::rel(0x80B7_8B84usize), local_84);
    write_u32(platform::rel(0x80B7_8B88usize), local_88);
    write_u32(platform::rel(0x80B7_8B8Cusize), local_74);
    write_u32(platform::rel(0x80B7_8B90usize), local_78);
    write_u32(platform::rel(0x80B7_8B94usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8B68u32), platform::rel(0x80B1_2BC0u32), platform::rel(0x80B7_8B58u32), local_78, local_74, local_88, local_84, local_80);
    let global_31 = read_u32(platform::rel(0x80B6_8EFCusize));
    let global_32 = read_u32(platform::rel(0x80B6_8F00usize));
    let global_33 = read_u32(platform::rel(0x80B6_8F04usize));
    let global_34 = read_u32(platform::rel(0x80B6_8F08usize));
    let global_35 = read_u32(platform::rel(0x80B6_8F0Cusize));
    let global_36 = read_u32(platform::rel(0x80B6_8F10usize));
    let global_37 = read_u32(platform::rel(0x80B6_8F14usize));
    let global_38 = read_u32(platform::rel(0x80B6_8F18usize));
    let global_39 = read_u32(platform::rel(0x80B6_8F1Cusize));
    write_u32(stack + 0x48, global_31);
    write_u32(stack + 0x4C, global_32);
    write_u32(stack + 0x50, global_33);
    write_u32(stack + 0x54, global_34);
    write_u32(stack + 0x58, global_35);
    write_u32(stack + 0x5C, global_36);
    write_u32(stack + 0x60, global_37);
    write_u32(stack + 0x64, global_38);
    write_u32(stack + 0x68, global_39);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8BA8u32), platform::rel(0x80B6_8FC0u32), platform::rel(0x80B6_8F14u32), global_38, global_37, global_36, global_35, global_34);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8BA8usize), platform::rel(0x80B6_9050u32));
    write_u32(platform::rel(0x80B7_8BB4usize), local_68);
    write_u32(platform::rel(0x80B7_8BB8usize), local_6c);
    write_u32(platform::rel(0x80B7_8BBCusize), local_70);
    write_u32(platform::rel(0x80B7_8BC0usize), local_5c);
    write_u32(platform::rel(0x80B7_8BC4usize), local_60);
    write_u32(platform::rel(0x80B7_8BC8usize), local_64);
    write_u32(platform::rel(0x80B7_8BCCusize), local_50);
    write_u32(platform::rel(0x80B7_8BD0usize), local_54);
    write_u32(platform::rel(0x80B7_8BD4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8BA8u32), platform::rel(0x80B1_2BC0u32), platform::rel(0x80B7_8B98u32), local_54, local_50, local_64, local_60, local_5c);
    let global_40 = read_u32(platform::rel(0x80B6_8F20usize));
    let global_41 = read_u32(platform::rel(0x80B6_8F24usize));
    let global_42 = read_u32(platform::rel(0x80B6_8F28usize));
    let global_43 = read_u32(platform::rel(0x80B6_8F2Cusize));
    let global_44 = read_u32(platform::rel(0x80B6_8F30usize));
    let global_45 = read_u32(platform::rel(0x80B6_8F34usize));
    let global_46 = read_u32(platform::rel(0x80B6_8F38usize));
    let global_47 = read_u32(platform::rel(0x80B6_8F3Cusize));
    let global_48 = read_u32(platform::rel(0x80B6_8F40usize));
    write_u32(stack + 0x24, global_40);
    write_u32(stack + 0x28, global_41);
    write_u32(stack + 0x2C, global_42);
    write_u32(stack + 0x30, global_43);
    write_u32(stack + 0x34, global_44);
    write_u32(stack + 0x38, global_45);
    write_u32(stack + 0x3C, global_46);
    write_u32(stack + 0x40, global_47);
    write_u32(stack + 0x44, global_48);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_2C90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B6_8F38u32), global_47, global_46, global_45, global_44, global_43, global_42, global_41);
    call2(0x8015_F7C0, platform::rel(0x80B7_8BE4u32), platform::rel(0x80B6_8FE0u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8BF0usize), local_44);
    write_u32(platform::rel(0x80B7_8BF4usize), local_48);
    write_u32(platform::rel(0x80B7_8BF8usize), local_4c);
    write_u32(platform::rel(0x80B7_8BFCusize), local_38);
    write_u32(platform::rel(0x80B7_8C00usize), local_3c);
    write_u32(platform::rel(0x80B7_8C04usize), local_40);
    write_u32(platform::rel(0x80B7_8C08usize), local_2c);
    write_u32(platform::rel(0x80B7_8C0Cusize), local_30);
    write_u32(platform::rel(0x80B7_8C10usize), local_34);
    write_u32(platform::rel(0x80B7_8BE4usize), platform::rel(0x80B6_901Cu32));
    write_u32(platform::rel(0x80B7_8C14usize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8BE4u32), platform::rel(0x80B1_2C20u32), platform::rel(0x80B7_8BD8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_49 = read_u32(platform::rel(0x80B6_8F44usize));
    let global_50 = read_u32(platform::rel(0x80B6_8F48usize));
    let global_51 = read_u32(platform::rel(0x80B6_8F4Cusize));
    let global_52 = read_u32(platform::rel(0x80B6_8F50usize));
    let global_53 = read_u32(platform::rel(0x80B6_8F54usize));
    let global_54 = read_u32(platform::rel(0x80B6_8F58usize));
    let global_55 = read_u32(platform::rel(0x80B6_8F5Cusize));
    let global_56 = read_u32(platform::rel(0x80B6_8F60usize));
    let global_57 = read_u32(platform::rel(0x80B6_8F64usize));
    write_u32(stack, global_49);
    write_u32(stack + 4, global_50);
    write_u32(stack + 8, global_51);
    write_u32(stack + 0xC, global_52);
    write_u32(stack + 0x10, global_53);
    write_u32(stack + 0x14, global_54);
    write_u32(stack + 0x18, global_55);
    write_u32(stack + 0x1C, global_56);
    write_u32(stack + 0x20, global_57);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_2C80usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B6_8F5Cu32), global_56, global_55, global_54, global_53, global_52, global_51, global_50);
    call2(0x8015_F7C0, platform::rel(0x80B7_8C24u32), platform::rel(0x80B6_8FFCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_8C30usize), local_20);
    write_u32(platform::rel(0x80B7_8C34usize), local_24);
    write_u32(platform::rel(0x80B7_8C38usize), local_28);
    write_u32(platform::rel(0x80B7_8C3Cusize), local_14);
    write_u32(platform::rel(0x80B7_8C40usize), local_18);
    write_u32(platform::rel(0x80B7_8C44usize), local_1c);
    write_u32(platform::rel(0x80B7_8C48usize), local_8);
    write_u32(platform::rel(0x80B7_8C4Cusize), local_c);
    write_u32(platform::rel(0x80B7_8C50usize), local_10);
    write_u32(platform::rel(0x80B7_8C24usize), platform::rel(0x80B6_901Cu32));
    write_u32(platform::rel(0x80B7_8C54usize), result_12);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80B7_8C24u32), platform::rel(0x80B1_2C20u32), platform::rel(0x80B7_8C18u32), local_c, local_8, local_1c, local_18, local_14);
    result_14
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B12CA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b12d80_80b12ca0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B1_2D80usize), field_30);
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
/// - Address: `0x80B12EF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b12ef0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B13420` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_80b135e0_80b13420(this: usize) -> u32 {
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        let result = call1(platform::rel(0x80B1_35E0usize), this as u32);
        if result != 0 {
            call1(platform::rel(0x80B1_3620usize), this as u32);
        }
    }
    write_u32(this + 0x558, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let global = read_f32(platform::rel(0x80B3_2118usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, global);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B134B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b134b0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B134E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b134e0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B134F0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn return_1_80b134f0() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B13500` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80064af0_80b13500(this: usize) -> u32 {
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
    let result_8 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    result_8
}

/// Stores 4 fields, starting at `+0x556`.
///
/// # Original (untabled)
/// - Address: `0x80B13C00` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_556_80b13c00(this: usize) {
    let global = read_f32(platform::rel(0x80B3_2120usize));
    write_u8(this + 0x556, 0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B13C20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b13c20() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B13CB0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80b13cb0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_2120usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B13CD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b13cd0() {
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80B13D70` (`d_enemiesNP`), 36 bytes.
pub unsafe fn call_8008c380_80b13d70(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2120usize));
    write_u8(this + 0x556, 0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B13DA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b13da0() {
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B13E10` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_e8_80b13e10(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_2190usize));
    let global_2 = read_f32(platform::rel(0x80B3_2120usize));
    let field_0 = read_f32(((field_348 << 2).wrapping_add((field_4.rotate_left(3) & 0x18).wrapping_add(platform::rel(0x80B3_20F8u32)))) as usize);
    write_f32(this + 0xE8, field_0);
    write_f32(this + 0xF4, field_0);
    write_f32(this + 0xF8, global);
    write_f32(this + 0xFC, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B13E50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b13e50() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80B14100` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80b14100(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80B14130` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80b14130(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B14160` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b14160() -> u32 {
    0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B14170` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8016d4b0_80b14170(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x55C) as u32) != 0 {
            if ((this + 0x55C) as u32) != 0 {
                write_u32(this + 0x55C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x55C) as u32, 0x8032_9958);
                if ((this + 0x55C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x55C) as u32, 0);
                }
            }
        }
        call2(0x8016_A340, (this + 0x544) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80B145C0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b145c0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B14650` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b14650(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B14CE0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80168fe0_80b14ce0(this: usize) -> u32 {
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
            return result_3;
        }
    }
    let global = read_f32(platform::rel(0x80B3_21A8usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x83C) as u32, global);
    result_4
}

/// Writes fixed values, starting at `+0x77C`.
///
/// # Original (untabled)
/// - Address: `0x80B14DA0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_77c_80b14da0(this: usize) {
    write_u32(this + 0x77C, 2);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B14EB0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_d4_80b14eb0(this: usize) -> u32 {
    let field_9d8 = u32::from(read_u8(this + 0x9D8));
    if field_9d8 != 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80B3_21B4usize));
    write_u16(this + 0x88C, 0xF400);
    write_f32(this + 0xF8, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_3CE8);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B14EF0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80b14ef0(this: usize) -> u32 {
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
        chosen = result_2;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B14FD0` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8016d4b0_80b14fd0(this: usize, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15210` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b15210(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B152A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b152a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B153D0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80b153d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B6_989Cu32), platform::rel(0x80B6_987Cu32), global);
    write_u32(this + 0x540, result);
    let result_2 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B6_989Cu32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B6_989Cu32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_6
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15510` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_8008c3e0_80b15510(arg3: u32) -> u32 {
    call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x80B3_21B8u32));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result_2
}

/// Stores 4 fields, starting at `+0x338`.
///
/// # Original (untabled)
/// - Address: `0x80B15560` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_338_80b15560(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_21E0usize));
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
/// - Address: `0x80B155B0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_801680e0_80b155b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_21E4usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    write_u8(this + 0x5B8, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15680` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_80b15680(this: usize) -> u32 {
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
/// - Address: `0x80B15860` (`d_enemiesNP`), 108 bytes.
pub unsafe fn create_80b15860() -> u32 {
    let result = call1(0x8016_28C0, 0x640);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_9B98u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_9B98u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        call1(0x8007_F7A0, result.wrapping_add(0x558));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B158D0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_80b159a0_80b158d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80B1_59A0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B3_2208usize));
    let global_2 = read_f32(platform::rel(0x80B3_2200usize));
    write_u32(stack, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_2218usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_2218usize) + 4)));
    write_u32(stack + 4, ((field_4 & 0xF).wrapping_add(1)) << 4);
    let global_4 = read_f32(platform::rel(0x80B3_2204usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xE4, global);
    write_f32(this + 0xDC, global_2);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xE0, (f64::from(fsubs(local_8, global_3)) * f64::from(global_4)) as f32);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_5A50usize), fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, (field_4 & 0xF).wrapping_add(1), fsubs(local_8, global_3), global_2, local_8 as f32, global_3 as f32);
    let global_5 = read_f32(platform::rel(0x80B3_220Cusize));
    let global_6 = read_f32(platform::rel(0x80B3_2200usize));
    let global_7 = read_f32(platform::rel(0x80B3_2210usize));
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x550, global_5);
    write_f32(this + 0x554, (f64::from(global_6) * f64::from(-(fsubs(local_8, global_3)))) as f32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15C20` (`d_enemiesNP`), 64 bytes.
pub unsafe fn step_through_8007fda0_80b15c20(arg3: u32) -> u32 {
    call1(0x8007_FDA0, arg3.wrapping_add(0x558));
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15D00` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_8016a5d0_80b15d00(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    call1(0x8007_F950, (this + 0x558) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15D60` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80b15d60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80B15EB0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80b15eb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B15FD0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80166a70_80b15fd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x58C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x58C), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x54C), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B165B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b165b0() -> u32 {
    1
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80B165C0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_3f4_80b165c0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, object_4 as u32, arg3, 0);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B165E0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_virtual_80b165e0(_arg3: u32, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(arg5 + 4) as usize;
    let object_394 = read_u32(object_4 + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_3, (object_4 + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method, result, platform::rel(0x80B7_8F38u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(object_4 + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_4, (object_4 + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_2 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x80B7_8EF8u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
            chosen_2 = result_4;
        } else {
            let field_8 = u32::from(read_u16(object_4 + 8));
            let field_8_2 = u32::from(read_u16(object_4_2 + 8));
            let chosen_3: u32;
            if field_8 == 0x11C {
                let chosen_4: u32;
                if field_8_2 == 0x11C {
                    let field_5c = read_f32(arg4 + 0x5C);
                    let global = read_f32(platform::rel(0x80B3_22CCusize));
                    let field_7c = read_f32(arg4 + 0x7C);
                    let field_ac = read_f32(object_4 + 0xAC);
                    write_f32(object_4 + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global) * f64::from(field_5c)) as f32)));
                    let field_b0 = read_f32(object_4 + 0xB0);
                    write_f32(object_4 + 0xB0, fadds(f64::from(field_b0), f64::from((f64::from(global) * f64::from(field_7c)) as f32)));
                    chosen_4 = platform::rel(0x80B3_0000u32);
                } else {
                    chosen_4 = field_8_2;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = field_8_2;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B166F0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8008c380_80b166f0(this: usize, arg4: u32, arg5: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B6_9E30usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call1(0x8008_C380, (this + 0x148) as u32);
    let result_2 = call3(0x8009_F840, this as u32, arg4, arg5);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B16760` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8008c380_80b16760(this: usize, arg4: u32, arg5: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B6_9E30usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call1(0x8008_C380, (this + 0x148) as u32);
    let result_2 = call3(0x8009_FE40, this as u32, arg4, arg5);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B167D0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_8008c380_80b167d0(this: usize, arg4: u32, arg5: u32) -> u32 {
    let field_628 = read_u32(this + 0x628);
    if field_628 == 0 {
        let global = read_f32(platform::rel(0x80B6_9E30usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        call1(0x8008_C380, (this + 0x148) as u32);
        call3(0x800A_08D0, this as u32, arg4, arg5);
    } else {
        call1(0x8009_7E50, this as u32);
    }
    1
}

/// Calls `0x800A0700`.
///
/// # Original (untabled)
/// - Address: `0x80B16860` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800a0700_80b16860(this: usize) -> u32 {
    let field_628 = read_u32(this + 0x628);
    if field_628 == 0 {
        let global = read_f32(platform::rel(0x80B6_9E30usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        call1(0x800A_0700, this as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B168B0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_800a0a30_80b168b0(this: usize) -> u32 {
    let field_628 = read_u32(this + 0x628);
    if field_628 == 0 {
        call1(0x800A_0A30, this as u32);
    } else {
        call1(0x8009_7EA0, this as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B168F0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_800b8700_80b168f0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_22D4usize));
    let global_2 = read_f32(platform::rel(0x80B3_22D0usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x18, field_ac);
    let global_3 = read_f32(platform::rel(0x80B3_22D8usize));
    write_u32(stack + 0x28, 0);
    let global_4 = read_f32(platform::rel(0x80B3_22DCusize));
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
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_f32(stack + 0x1C, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x20, field_b4);
    write_f32(stack + 0xC, global);
    write_f32(stack + 0x10, global);
    write_f32(stack + 0x14, global_3);
    write_u32(stack + 0x24, 0);
    write_f32(stack + 0x28, field_ac);
    write_f32(stack + 0x2C, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x30, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_3);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x3C, global_3);
    write_f32(stack + 0x40, global_4);
    write_f32(stack + 0x44, global_4);
    write_f32(stack + 0x48, global_4);
    write_f32(stack + 0x4C, global_4);
    write_f32(stack + 0x50, global_4);
    write_f32(stack + 0x54, global_4);
    write_f32(stack + 0x58, global_4);
    write_f32(stack + 0x5C, global_4);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, platform::rel(0x80B3_2230u32), global_3, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B16A10` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_80166ef0_80b16a10(this: usize) -> u32 {
    let field_628 = read_u32(this + 0x628);
    let chosen: u32;
    if field_628 == 0 {
        let global = read_f32(platform::rel(0x80B3_22DCusize));
        let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x5C4) as u32, 0, global);
        let global_2 = read_f32(platform::rel(0x80B3_22DCusize));
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x58C) as u32, global_2);
        let global_3 = read_f32(platform::rel(0x80B6_9E30usize));
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
        chosen = platform::rel(0x80B7_0000u32);
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B17170` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8009ea30_80b17170(this: usize) -> u32 {
    let field_628 = read_u32(this + 0x628);
    if field_628 == 0 {
        let global = read_u32(0x8042_C298);
        let global_2 = read_f32(0x8042_C29C);
        let method_call = platform::guest_fn!(0x8009_EA30, fn(u32, u32, f32) -> u32);
        let result = method_call((this + 0x464) as u32, global, global_2);
        return result;
    }
    let global_3 = read_f32(platform::rel(0x80B3_2300usize));
    let method_call = platform::guest_fn!(0x8009_EA30, fn(u32, u32, f32) -> u32);
    let result_2 = method_call((this + 0x464) as u32, 0x10, global_3);
    result_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B17770` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80b17770(this: usize) {
    let global = read_f32(platform::rel(0x80B3_22DCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B17790` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b17790() {
}

/// Calls `0x80B16EE0`.
///
/// # Original (untabled)
/// - Address: `0x80B177A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80b16ee0_80b177a0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B6_9E34usize));
    write_f32(this + 0x610, global);
    let result = call1(platform::rel(0x80B1_6EE0usize), this as u32);
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B177B0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80b177b0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_22DCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B177D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b177d0() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B17830` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80b17830(this: usize) {
    let global = read_f32(platform::rel(0x80B3_22DCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B17850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b17850() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B179C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b179c0() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80B17D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80b17d40(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B17D50` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8006cde0_80b17d50(this: usize) -> u32 {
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
    let field_7f4cdca8 = read_u16(((field_459_2 << 1).wrapping_add(platform::rel(0x80B3_2358u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7f4cdca8) as u16);
    call3(0x8006_CDE0, this as u32, platform::rel(0x80B3_2358u32), field_102);
    call1(0x8009_55F0, this as u32);
    let result_3 = call1(platform::rel(0x80B1_6EE0usize), this as u32);
    result_3
}

/// Calls `0x800A7E90`.
///
/// # Original (untabled)
/// - Address: `0x80B17DE0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800a7e90_80b17de0(this: usize) -> u32 {
    let result = call1(0x800A_7E90, this as u32);
    write_u32(this + 0x63C, 0);
    write_u32(this + 0x638, 0);
    result
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80B17E20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80b17e20(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B18000` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80166a70_80b18000(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_6A70, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x58C) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x58C), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x54C), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x52C), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B180A0` (`d_enemiesNP`), 1244 bytes.
pub unsafe fn step_through_8015f7c0_80b180a0() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_A430usize));
    let global_2 = read_u32(platform::rel(0x80B6_A434usize));
    let global_3 = read_u32(platform::rel(0x80B6_A438usize));
    let global_4 = read_u32(platform::rel(0x80B6_A43Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_A440usize));
    let global_6 = read_u32(platform::rel(0x80B6_A444usize));
    let global_7 = read_u32(platform::rel(0x80B6_A448usize));
    let global_8 = read_u32(platform::rel(0x80B6_A44Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_A450usize));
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
    method_call(platform::rel(0x80B7_8EB8u32), platform::rel(0x80B6_A508u32), platform::rel(0x80B6_A448u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_8EB8usize), platform::rel(0x80B6_A5F8u32));
    write_u32(platform::rel(0x80B7_8EC4usize), local_d4);
    write_u32(platform::rel(0x80B7_8EC8usize), local_d8);
    write_u32(platform::rel(0x80B7_8ECCusize), local_dc);
    write_u32(platform::rel(0x80B7_8ED0usize), local_c8);
    write_u32(platform::rel(0x80B7_8ED4usize), local_cc);
    write_u32(platform::rel(0x80B7_8ED8usize), local_d0);
    write_u32(platform::rel(0x80B7_8EDCusize), local_bc);
    write_u32(platform::rel(0x80B7_8EE0usize), local_c0);
    write_u32(platform::rel(0x80B7_8EE4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8EB8u32), platform::rel(0x80B1_8580u32), platform::rel(0x80B7_8EA8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B6_A454usize));
    let global_11 = read_u32(platform::rel(0x80B6_A458usize));
    let global_12 = read_u32(platform::rel(0x80B6_A45Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_A460usize));
    let global_14 = read_u32(platform::rel(0x80B6_A464usize));
    let global_15 = read_u32(platform::rel(0x80B6_A468usize));
    let global_16 = read_u32(platform::rel(0x80B6_A46Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_A470usize));
    let global_18 = read_u32(platform::rel(0x80B6_A474usize));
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
    method_call(platform::rel(0x80B7_8EF8u32), platform::rel(0x80B6_A524u32), platform::rel(0x80B6_A46Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_8EF8usize), platform::rel(0x80B6_A5F8u32));
    write_u32(platform::rel(0x80B7_8F04usize), local_b0);
    write_u32(platform::rel(0x80B7_8F08usize), local_b4);
    write_u32(platform::rel(0x80B7_8F0Cusize), local_b8);
    write_u32(platform::rel(0x80B7_8F10usize), local_a4);
    write_u32(platform::rel(0x80B7_8F14usize), local_a8);
    write_u32(platform::rel(0x80B7_8F18usize), local_ac);
    write_u32(platform::rel(0x80B7_8F1Cusize), local_98);
    write_u32(platform::rel(0x80B7_8F20usize), local_9c);
    write_u32(platform::rel(0x80B7_8F24usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8EF8u32), platform::rel(0x80B1_8580u32), platform::rel(0x80B7_8EE8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B6_A478usize));
    let global_20 = read_u32(platform::rel(0x80B6_A47Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_A480usize));
    let global_22 = read_u32(platform::rel(0x80B6_A484usize));
    let global_23 = read_u32(platform::rel(0x80B6_A488usize));
    let global_24 = read_u32(platform::rel(0x80B6_A48Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_A490usize));
    let global_26 = read_u32(platform::rel(0x80B6_A494usize));
    let global_27 = read_u32(platform::rel(0x80B6_A498usize));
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
    method_call(platform::rel(0x80B7_8F38u32), platform::rel(0x80B6_A544u32), platform::rel(0x80B6_A490u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_8F38usize), platform::rel(0x80B6_A5F8u32));
    write_u32(platform::rel(0x80B7_8F44usize), local_8c);
    write_u32(platform::rel(0x80B7_8F48usize), local_90);
    write_u32(platform::rel(0x80B7_8F4Cusize), local_94);
    write_u32(platform::rel(0x80B7_8F50usize), local_80);
    write_u32(platform::rel(0x80B7_8F54usize), local_84);
    write_u32(platform::rel(0x80B7_8F58usize), local_88);
    write_u32(platform::rel(0x80B7_8F5Cusize), local_74);
    write_u32(platform::rel(0x80B7_8F60usize), local_78);
    write_u32(platform::rel(0x80B7_8F64usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8F38u32), platform::rel(0x80B1_8580u32), platform::rel(0x80B7_8F28u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B6_A49Cusize));
    let global_29 = read_u32(platform::rel(0x80B6_A4A0usize));
    let global_30 = read_u32(platform::rel(0x80B6_A4A4usize));
    let global_31 = read_u32(platform::rel(0x80B6_A4A8usize));
    let global_32 = read_u32(platform::rel(0x80B6_A4ACusize));
    let global_33 = read_u32(platform::rel(0x80B6_A4B0usize));
    let global_34 = read_u32(platform::rel(0x80B6_A4B4usize));
    let global_35 = read_u32(platform::rel(0x80B6_A4B8usize));
    let global_36 = read_u32(platform::rel(0x80B6_A4BCusize));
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
    method_call(platform::rel(0x80B7_8F78u32), platform::rel(0x80B6_A564u32), platform::rel(0x80B6_A4B4u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_8F78usize), platform::rel(0x80B6_A5F8u32));
    write_u32(platform::rel(0x80B7_8F84usize), local_68);
    write_u32(platform::rel(0x80B7_8F88usize), local_6c);
    write_u32(platform::rel(0x80B7_8F8Cusize), local_70);
    write_u32(platform::rel(0x80B7_8F90usize), local_5c);
    write_u32(platform::rel(0x80B7_8F94usize), local_60);
    write_u32(platform::rel(0x80B7_8F98usize), local_64);
    write_u32(platform::rel(0x80B7_8F9Cusize), local_50);
    write_u32(platform::rel(0x80B7_8FA0usize), local_54);
    write_u32(platform::rel(0x80B7_8FA4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8F78u32), platform::rel(0x80B1_8580u32), platform::rel(0x80B7_8F68u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B6_A4C0usize));
    let global_38 = read_u32(platform::rel(0x80B6_A4C4usize));
    let global_39 = read_u32(platform::rel(0x80B6_A4C8usize));
    let global_40 = read_u32(platform::rel(0x80B6_A4CCusize));
    let global_41 = read_u32(platform::rel(0x80B6_A4D0usize));
    let global_42 = read_u32(platform::rel(0x80B6_A4D4usize));
    let global_43 = read_u32(platform::rel(0x80B6_A4D8usize));
    let global_44 = read_u32(platform::rel(0x80B6_A4DCusize));
    let global_45 = read_u32(platform::rel(0x80B6_A4E0usize));
    write_u32(stack + 0x24, global_37);
    write_u32(stack + 0x28, global_38);
    write_u32(stack + 0x2C, global_39);
    write_u32(stack + 0x30, global_40);
    write_u32(stack + 0x34, global_41);
    write_u32(stack + 0x38, global_42);
    write_u32(stack + 0x3C, global_43);
    write_u32(stack + 0x40, global_44);
    write_u32(stack + 0x44, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_8650usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B6_A4D8u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_8FB4u32), platform::rel(0x80B6_A588u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_8FC0usize), local_44);
    write_u32(platform::rel(0x80B7_8FC4usize), local_48);
    write_u32(platform::rel(0x80B7_8FC8usize), local_4c);
    write_u32(platform::rel(0x80B7_8FCCusize), local_38);
    write_u32(platform::rel(0x80B7_8FD0usize), local_3c);
    write_u32(platform::rel(0x80B7_8FD4usize), local_40);
    write_u32(platform::rel(0x80B7_8FD8usize), local_2c);
    write_u32(platform::rel(0x80B7_8FDCusize), local_30);
    write_u32(platform::rel(0x80B7_8FE0usize), local_34);
    write_u32(platform::rel(0x80B7_8FB4usize), platform::rel(0x80B6_A5C4u32));
    write_u32(platform::rel(0x80B7_8FE4usize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_8FB4u32), platform::rel(0x80B1_85E0u32), platform::rel(0x80B7_8FA8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B6_A4E4usize));
    let global_47 = read_u32(platform::rel(0x80B6_A4E8usize));
    let global_48 = read_u32(platform::rel(0x80B6_A4ECusize));
    let global_49 = read_u32(platform::rel(0x80B6_A4F0usize));
    let global_50 = read_u32(platform::rel(0x80B6_A4F4usize));
    let global_51 = read_u32(platform::rel(0x80B6_A4F8usize));
    let global_52 = read_u32(platform::rel(0x80B6_A4FCusize));
    let global_53 = read_u32(platform::rel(0x80B6_A500usize));
    let global_54 = read_u32(platform::rel(0x80B6_A504usize));
    write_u32(stack, global_46);
    write_u32(stack + 4, global_47);
    write_u32(stack + 8, global_48);
    write_u32(stack + 0xC, global_49);
    write_u32(stack + 0x10, global_50);
    write_u32(stack + 0x14, global_51);
    write_u32(stack + 0x18, global_52);
    write_u32(stack + 0x1C, global_53);
    write_u32(stack + 0x20, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_8640usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B6_A4FCu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B7_8FF4u32), platform::rel(0x80B6_A5A8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_9000usize), local_20);
    write_u32(platform::rel(0x80B7_9004usize), local_24);
    write_u32(platform::rel(0x80B7_9008usize), local_28);
    write_u32(platform::rel(0x80B7_900Cusize), local_14);
    write_u32(platform::rel(0x80B7_9010usize), local_18);
    write_u32(platform::rel(0x80B7_9014usize), local_1c);
    write_u32(platform::rel(0x80B7_9018usize), local_8);
    write_u32(platform::rel(0x80B7_901Cusize), local_c);
    write_u32(platform::rel(0x80B7_9020usize), local_10);
    write_u32(platform::rel(0x80B7_8FF4usize), platform::rel(0x80B6_A5C4u32));
    write_u32(platform::rel(0x80B7_9024usize), result_12);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80B7_8FF4u32), platform::rel(0x80B1_85E0u32), platform::rel(0x80B7_8FE8u32), local_c, local_8, local_1c, local_18, local_14);
    result_14
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B18660` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b18740_80b18660(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B1_8740usize), field_30);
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
/// - Address: `0x80B188B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b188b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B18C30` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_80070ba0_80b18c30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_23F4usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8007_0BA0, fn(u32, f32, f32) -> u32);
    let result = method_call(0, fadds(f64::from(global), f64::from(field_ac)), fsubs(f64::from(field_b0), f64::from(global)));
    if result & 0x0001_0000 == 0 {
        call2(0x8006_4D10, this as u32, 1);
    } else {
        let result_3 = call1(platform::rel(0x80B1_8CC0usize), this as u32);
        if result_3 != 0 {
            call1(platform::rel(0x80B1_8B00usize), this as u32);
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x80B18F20`.
///
/// # Original (untabled)
/// - Address: `0x80B18D20` (`d_enemiesNP`), 112 bytes.
pub unsafe fn call_80b18f20_80b18d20(this: usize, arg4: usize) -> u32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x80B3_23F8usize));
    let chosen: u32;
    if field_0.abs() < global {
        chosen = 0;
    } else {
        let global_2 = read_f32(platform::rel(0x80B3_23F0usize));
        let global_3 = read_f32(platform::rel(0x80B3_23E8usize));
        let global_4 = read_f32(platform::rel(0x80B3_23FCusize));
        write_f32(this + 0x398, global_2);
        write_f32(this + 0x39C, global_3);
        write_f32(this + 0x3A0, global_4);
        write_f32(this + 0x3A4, global_2);
        let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32) -> u32);
        let result = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_3, global_2);
        chosen = result.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B18DF0` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80b18f20_80b18df0(this: usize, arg4: usize) -> u32 {
    let field_4 = read_f32(arg4 + 4);
    let global = read_f32(platform::rel(0x80B3_2404usize));
    let chosen: u32;
    if field_4 > global {
        let global_2 = read_f32(platform::rel(0x80B3_2408usize));
        if !(field_4 < global_2) {
            let global_3 = read_f32(platform::rel(0x80B3_2400usize));
            let global_4 = read_f32(platform::rel(0x80B3_23E8usize));
            let global_5 = read_f32(platform::rel(0x80B3_23F0usize));
            let global_6 = read_f32(platform::rel(0x80B3_23ECusize));
            write_f32(this + 0x398, global_3);
            write_f32(this + 0x39C, global_4);
            write_f32(this + 0x3A0, global_5);
            write_f32(this + 0x3A4, global_6);
            let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
            let result = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_5, global_4, global_3);
            return result.leading_zeros() >> 5;
        }
        let global_7 = read_f32(platform::rel(0x80B3_240Cusize));
        let field_0 = read_f32(arg4);
        if !(global_7 == field_0) {
            let global_8 = read_f32(platform::rel(0x80B3_2410usize));
            if !(global_8 == field_0) {
                let global_9 = read_f32(platform::rel(0x80B3_2400usize));
                let global_10 = read_f32(platform::rel(0x80B3_23E8usize));
                let global_11 = read_f32(platform::rel(0x80B3_23F0usize));
                let global_12 = read_f32(platform::rel(0x80B3_23ECusize));
                write_f32(this + 0x398, global_9);
                write_f32(this + 0x39C, global_10);
                write_f32(this + 0x3A0, global_11);
                write_f32(this + 0x3A4, global_12);
                let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
                let result_2 = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_11, global_10, global_9);
                return result_2.leading_zeros() >> 5;
            }
        }
        chosen = 0;
    } else {
        let global_13 = read_f32(platform::rel(0x80B3_2400usize));
        let global_14 = read_f32(platform::rel(0x80B3_23E8usize));
        let global_15 = read_f32(platform::rel(0x80B3_23F0usize));
        let global_16 = read_f32(platform::rel(0x80B3_23ECusize));
        write_f32(this + 0x398, global_13);
        write_f32(this + 0x39C, global_14);
        write_f32(this + 0x3A0, global_15);
        write_f32(this + 0x3A4, global_16);
        let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
        let result_3 = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_15, global_14, global_13);
        chosen = result_3.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B18E90` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80b18f20_80b18e90(this: usize, arg4: usize) -> u32 {
    let field_4 = read_f32(arg4 + 4);
    let global = read_f32(platform::rel(0x80B3_2404usize));
    let chosen: u32;
    if field_4 > global {
        let global_2 = read_f32(platform::rel(0x80B3_2408usize));
        if !(field_4 < global_2) {
            let global_3 = read_f32(platform::rel(0x80B3_23E8usize));
            let global_4 = read_f32(platform::rel(0x80B3_23FCusize));
            let global_5 = read_f32(platform::rel(0x80B3_23ECusize));
            write_f32(this + 0x398, global_3);
            write_f32(this + 0x39C, global_3);
            write_f32(this + 0x3A0, global_4);
            write_f32(this + 0x3A4, global_5);
            let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32) -> u32);
            let result = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_4, global_3);
            return result.leading_zeros() >> 5;
        }
        let field_0 = read_f32(arg4);
        if !(global_2 == field_0) {
            let global_6 = read_f32(platform::rel(0x80B3_2414usize));
            if !(global_6 == field_0) {
                let global_7 = read_f32(platform::rel(0x80B3_23E8usize));
                let global_8 = read_f32(platform::rel(0x80B3_23FCusize));
                let global_9 = read_f32(platform::rel(0x80B3_23ECusize));
                write_f32(this + 0x398, global_7);
                write_f32(this + 0x39C, global_7);
                write_f32(this + 0x3A0, global_8);
                write_f32(this + 0x3A4, global_9);
                let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32) -> u32);
                let result_2 = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_8, global_7);
                return result_2.leading_zeros() >> 5;
            }
        }
        chosen = 0;
    } else {
        let global_10 = read_f32(platform::rel(0x80B3_23E8usize));
        let global_11 = read_f32(platform::rel(0x80B3_23FCusize));
        let global_12 = read_f32(platform::rel(0x80B3_23ECusize));
        write_f32(this + 0x398, global_10);
        write_f32(this + 0x39C, global_10);
        write_f32(this + 0x3A0, global_11);
        write_f32(this + 0x3A4, global_12);
        let method_call = platform::guest_fn!(platform::rel(0x80B1_8F20usize), fn(u32, u32, u32, f32, f32) -> u32);
        let result_3 = method_call(this as u32, 0, platform::rel(0x80B3_2360u32), global_11, global_10);
        chosen = result_3.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B19010` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80b19010(arg3: u32, arg4: u32) {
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
/// - Address: `0x80B19070` (`d_enemiesNP`), 84 bytes.
pub unsafe fn create_80b19070() -> u32 {
    let result = call1(0x8016_28C0, 0x540);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_A720u32));
        write_u32(result.wrapping_add(0x524) as usize, 0);
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B190D0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_800b30c0_80b190d0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x52A, field_4 as u8);
    write_u16(this + 0x528, 8);
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32, u32) -> f32);
    let result = method_call(this as u32, field_4);
    write_f32(this + 0x53C, result);
    call1(platform::rel(0x80B1_91B0usize), this as u32);
    write_u8(this + 0x124, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_9038u32));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B19500` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b19500() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B19590` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b19590() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B195A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b195a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B19680` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b19680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B19690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b19690() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B19740` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80b19740(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B197A0` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80b197a0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_A9A0usize));
    let global_2 = read_u32(platform::rel(0x80B6_A9A4usize));
    let global_3 = read_u32(platform::rel(0x80B6_A9A8usize));
    let global_4 = read_u32(platform::rel(0x80B6_A9ACusize));
    let global_5 = read_u32(platform::rel(0x80B6_A9B0usize));
    let global_6 = read_u32(platform::rel(0x80B6_A9B4usize));
    let global_7 = read_u32(platform::rel(0x80B6_A9B8usize));
    let global_8 = read_u32(platform::rel(0x80B6_A9BCusize));
    let global_9 = read_u32(platform::rel(0x80B6_A9C0usize));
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
    method_call(platform::rel(0x80B7_9038u32), platform::rel(0x80B6_AA10u32), platform::rel(0x80B6_A9B8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_9038usize), platform::rel(0x80B6_AA74u32));
    write_u32(platform::rel(0x80B7_9044usize), local_68);
    write_u32(platform::rel(0x80B7_9048usize), local_6c);
    write_u32(platform::rel(0x80B7_904Cusize), local_70);
    write_u32(platform::rel(0x80B7_9050usize), local_5c);
    write_u32(platform::rel(0x80B7_9054usize), local_60);
    write_u32(platform::rel(0x80B7_9058usize), local_64);
    write_u32(platform::rel(0x80B7_905Cusize), local_50);
    write_u32(platform::rel(0x80B7_9060usize), local_54);
    write_u32(platform::rel(0x80B7_9064usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9038u32), platform::rel(0x80B1_9A20u32), platform::rel(0x80B7_9028u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B6_A9C4usize));
    let global_11 = read_u32(platform::rel(0x80B6_A9C8usize));
    let global_12 = read_u32(platform::rel(0x80B6_A9CCusize));
    let global_13 = read_u32(platform::rel(0x80B6_A9D0usize));
    let global_14 = read_u32(platform::rel(0x80B6_A9D4usize));
    let global_15 = read_u32(platform::rel(0x80B6_A9D8usize));
    let global_16 = read_u32(platform::rel(0x80B6_A9DCusize));
    let global_17 = read_u32(platform::rel(0x80B6_A9E0usize));
    let global_18 = read_u32(platform::rel(0x80B6_A9E4usize));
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
    method_call(platform::rel(0x80B7_9078u32), platform::rel(0x80B6_AA30u32), platform::rel(0x80B6_A9DCu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_9078usize), platform::rel(0x80B6_AA74u32));
    write_u32(platform::rel(0x80B7_9084usize), local_44);
    write_u32(platform::rel(0x80B7_9088usize), local_48);
    write_u32(platform::rel(0x80B7_908Cusize), local_4c);
    write_u32(platform::rel(0x80B7_9090usize), local_38);
    write_u32(platform::rel(0x80B7_9094usize), local_3c);
    write_u32(platform::rel(0x80B7_9098usize), local_40);
    write_u32(platform::rel(0x80B7_909Cusize), local_2c);
    write_u32(platform::rel(0x80B7_90A0usize), local_30);
    write_u32(platform::rel(0x80B7_90A4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9078u32), platform::rel(0x80B1_9A20u32), platform::rel(0x80B7_9068u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B6_A9E8usize));
    let global_20 = read_u32(platform::rel(0x80B6_A9ECusize));
    let global_21 = read_u32(platform::rel(0x80B6_A9F0usize));
    let global_22 = read_u32(platform::rel(0x80B6_A9F4usize));
    let global_23 = read_u32(platform::rel(0x80B6_A9F8usize));
    let global_24 = read_u32(platform::rel(0x80B6_A9FCusize));
    let global_25 = read_u32(platform::rel(0x80B6_AA00usize));
    let global_26 = read_u32(platform::rel(0x80B6_AA04usize));
    let global_27 = read_u32(platform::rel(0x80B6_AA08usize));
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
    method_call(platform::rel(0x80B7_90B8u32), platform::rel(0x80B6_AA50u32), platform::rel(0x80B6_AA00u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_90B8usize), platform::rel(0x80B6_AA74u32));
    write_u32(platform::rel(0x80B7_90C4usize), local_20);
    write_u32(platform::rel(0x80B7_90C8usize), local_24);
    write_u32(platform::rel(0x80B7_90CCusize), local_28);
    write_u32(platform::rel(0x80B7_90D0usize), local_14);
    write_u32(platform::rel(0x80B7_90D4usize), local_18);
    write_u32(platform::rel(0x80B7_90D8usize), local_1c);
    write_u32(platform::rel(0x80B7_90DCusize), global_19);
    write_u32(platform::rel(0x80B7_90E0usize), local_c);
    write_u32(platform::rel(0x80B7_90E4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_90B8u32), platform::rel(0x80B1_9A20u32), platform::rel(0x80B7_90A8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B19A80` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b19a80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B19B10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b19b10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B19BF0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn call_slot_d4_80b19bf0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x124, 0);
    write_u8(this + 0x52E, ((field_4 >> 4) & 0xF) as u8);
    write_u8(this + 0x52D, ((field_4 >> 8) & 0xFF) as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call4(method, this as u32, platform::rel(0x80B7_90F8u32), (field_4 >> 4) & 0xF, field_4);
    let global = read_f32(platform::rel(0x80B3_2438usize));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    1
}

/// Writes fixed values, starting at `+0x528`.
///
/// # Original (untabled)
/// - Address: `0x80B19F70` (`d_enemiesNP`), 24 bytes.
pub unsafe fn reset_528_80b19f70(this: usize) {
    write_u16(this + 0x528, 0);
    write_u16(this + 0x500, 2);
    write_u32(this + 0x524, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B19F90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b19f90() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1A0B0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80b1a0b0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_AD38usize));
    let global_2 = read_u32(platform::rel(0x80B6_AD44usize));
    let global_3 = read_u32(platform::rel(0x80B6_AD3Cusize));
    let global_4 = read_u32(platform::rel(0x80B6_AD40usize));
    let global_5 = read_u32(platform::rel(0x80B6_AD48usize));
    let global_6 = read_u32(platform::rel(0x80B6_AD4Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_AD50usize));
    let global_8 = read_u32(platform::rel(0x80B6_AD54usize));
    let global_9 = read_u32(platform::rel(0x80B6_AD58usize));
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
    method_call(platform::rel(0x80B7_90F8u32), platform::rel(0x80B6_AD5Cu32), platform::rel(0x80B6_AD50u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_90F8usize), platform::rel(0x80B6_AD80u32));
    write_u32(platform::rel(0x80B7_9104usize), local_20);
    write_u32(platform::rel(0x80B7_9108usize), local_24);
    write_u32(platform::rel(0x80B7_910Cusize), local_28);
    write_u32(platform::rel(0x80B7_9110usize), local_14);
    write_u32(platform::rel(0x80B7_9114usize), local_18);
    write_u32(platform::rel(0x80B7_9118usize), local_1c);
    write_u32(platform::rel(0x80B7_911Cusize), local_8);
    write_u32(platform::rel(0x80B7_9120usize), local_c);
    write_u32(platform::rel(0x80B7_9124usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_90F8u32), platform::rel(0x80B1_A1C0u32), platform::rel(0x80B7_90E8u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1A220` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b1a220(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B1A2B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b1a2b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80B1A3E0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80b1a3e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1A670` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80b1a830_80b1a670(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let global = read_f32(platform::rel(0x80B3_24B0usize));
    let field_5c0 = read_f32(this + 0x5C0);
    let global_2 = read_f32(platform::rel(0x80B3_24B4usize));
    let global_3 = read_f32(platform::rel(0x80B3_24A4usize));
    let global_4 = read_f32(platform::rel(0x80B3_24B8usize));
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, (f64::from(global) * f64::from(field_5c0)) as f32);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, (f64::from(global) * f64::from(field_5c0)) as f32);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, fadds(f64::from(global_3), f64::from((f64::from(global) * f64::from(field_5c0)) as f32)));
    let method_call = platform::guest_fn!(platform::rel(0x80B1_A830usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, global_4, global_2, (f64::from(global) * f64::from(field_5c0)) as f32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B1A710` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b1a710(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1A740` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1a740() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B1A750` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b1a750() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1AB40` (`d_enemiesNP`), 400 bytes.
pub unsafe fn step_through_80064a30_80b1ab40(this: usize, arg4: usize, arg5: usize) -> u32 {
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
    let global = read_f32(platform::rel(0x80B3_24F0usize));
    write_f32(stack, field_90);
    write_f32(stack + 4, field_94);
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 8) as u32, field_94, field_90);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x160) as usize;
    call2(method, this as u32, object_4 as u32);
    let global_2 = read_u32(platform::rel(0x80B3_24D0usize));
    let global_3 = read_u32(platform::rel(0x80B3_24D4usize));
    let global_4 = read_u32(platform::rel(0x80B3_24D8usize));
    let global_5 = read_u32(platform::rel(0x80B3_24DCusize));
    let global_6 = read_u32(platform::rel(0x80B3_24E0usize));
    let global_7 = read_u32(platform::rel(0x80B3_24E4usize));
    let global_8 = read_u32(platform::rel(0x80B3_24E8usize));
    let global_9 = read_u32(platform::rel(0x80B3_24ECusize));
    write_u32(stack + 0x18, global_2);
    let field_7fbd3e50 = read_f32(((((result & 0xFF).rotate_left(2)) & 0x3FC).wrapping_sub(0x7FBD_3E50)) as usize);
    write_u32(stack + 0x1C, global_3);
    let global_10 = read_f32(0x8042_C2D4);
    write_u32(stack + 0x20, global_4);
    let global_11 = read_f32(0x8042_C2D8);
    write_u32(stack + 0x24, global_5);
    let global_12 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x28, global_6);
    write_u32(stack + 0x2C, global_7);
    write_u32(stack + 0x30, global_8);
    write_u32(stack + 0x34, global_9);
    write_f32(stack + 0x18, field_7fbd3e50);
    write_f32(stack + 0x1C, global_10);
    write_f32(stack + 0x20, global_11);
    write_f32(stack + 0x24, global_12);
    let method_call = platform::guest_fn!(0x8009_F690, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(object_4 as u32, 0x8043_0000, 0x8043_0000, 0x8043_0000, 0x8042_C1B0, global_9, global_8, global_7, global_11, global_10, field_7fbd3e50);
    let local_24 = read_f32(stack + 0x1C);
    let local_20 = read_f32(stack + 0x18);
    let local_28 = read_f32(stack + 0x20);
    let local_2c = read_f32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_38 = read_u32(stack + 0x30);
    write_u32(this + 0x428, result_5);
    write_u32(stack + 0x2C, result_5);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_20);
    write_f32(this + 0x418, local_24);
    write_f32(this + 0x41C, local_28);
    write_f32(this + 0x420, local_2c);
    write_u32(this + 0x424, local_30);
    write_u32(this + 0x42C, local_38);
    write_u8(this + 0x430, (result & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u8(stack + 0x34, (result & 0xFF) as u8);
    write_u8(stack + 0x35, field_0 as u8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1AF80` (`d_enemiesNP`), 344 bytes.
pub unsafe fn step_through_800b8700_80b1af80(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_2498usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_5e4 = read_u32(this + 0x5E4);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(stack + 0x14, field_b4);
    if field_5e4 != 0 {
        let global_2 = read_f32(platform::rel(0x80B3_2504usize));
        let global_3 = read_f32(platform::rel(0x80B3_2508usize));
        let global_4 = read_f32(platform::rel(0x80B3_250Cusize));
        write_f32(stack, global_2);
        write_f32(stack + 4, global_3);
        write_f32(stack + 8, global_4);
    } else {
        let global_5 = read_f32(platform::rel(0x80B3_2510usize));
        let global_6 = read_f32(platform::rel(0x80B3_2514usize));
        let global_7 = read_f32(platform::rel(0x80B3_250Cusize));
        write_f32(stack, global_5);
        write_f32(stack + 4, global_6);
        write_f32(stack + 8, global_7);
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
    let global_8 = read_f32(platform::rel(0x80B3_24B4usize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0x0002_0001);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack + 0x28, local_8);
    write_f32(stack + 0x2C, local_c);
    write_f32(stack + 0x30, local_10);
    write_f32(stack + 0x34, global_8);
    write_f32(stack + 0x38, global_8);
    write_f32(stack + 0x3C, global_8);
    write_f32(stack + 0x40, global_8);
    write_f32(stack + 0x44, global_8);
    write_f32(stack + 0x48, global_8);
    write_f32(stack + 0x4C, global_8);
    write_f32(stack + 0x50, global_8);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B3_2440u32), local_1c, local_18, local_14, local_10, local_c, local_8);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x800967A0`.
///
/// # Original (untabled)
/// - Address: `0x80B1B100` (`d_enemiesNP`), 12 bytes.
pub unsafe fn call_800967a0_80b1b100(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2518usize));
    let method_call = platform::guest_fn!(0x8009_67A0, fn(u32, f32) -> u32);
    let result = method_call(arg3, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1B220` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1b220() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B1B3C0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80b1b3c0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_24B4usize));
    write_f32(this + 0xE8, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1B3E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1b3e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1B5B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1b5b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1B780` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1b780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1B8E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1b8e0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1BA50` (`d_enemiesNP`), 436 bytes.
pub unsafe fn step_through_8023a0b0_80b1ba50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B6_AE18u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_24B4usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B3_2498usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    let field_5e0 = read_u32(this + 0x5E0);
    let field_430 = u32::from(read_u8(this + 0x430));
    let global_3 = read_f32(platform::rel(0x80B3_24B4usize));
    let field_418 = read_f32(this + 0x418);
    let field_414 = read_f32(this + 0x414);
    let field_41c = read_f32(this + 0x41C);
    let global_4 = read_f32(platform::rel(0x80B3_2538usize));
    let field_420 = read_f32(this + 0x420);
    write_u32(this + 0x274, 0);
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, field_418);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, field_41c);
    write_f32(this + 0xFC, global_3);
    write_f32(this + 0xB4, global_4);
    write_u8(this + 0x459, field_430 as u8);
    write_f32(this + 0x11C, global_3);
    write_f32(this + 0x114, field_420);
    write_u8(this + 0x348, field_5e0 as u8);
    if field_5e0 & 0xFF == field_430 {
        let field_7f4cdad0 = read_u16(((((field_5e0 & 0xFF).rotate_left(1)) & 0x1FE).wrapping_add(platform::rel(0x80B3_2530u32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4cdad0 as u16);
    } else {
        let field_7f4cdacc = read_u16(((((field_5e0 & 0xFF).rotate_left(1)) & 0x1FE).wrapping_add(platform::rel(0x80B3_2534u32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4cdacc as u16);
    }
    let field_31c = read_f32(this + 0x31C);
    let global_5 = read_f32(platform::rel(0x80B3_250Cusize));
    let field_428 = read_u32(this + 0x428);
    let field_431 = u32::from(read_u8(this + 0x431));
    write_u16(this + 0x5D2, 0);
    write_f32(this + 0x31C, (f64::from(field_31c) * f64::from(global_5)) as f32);
    if (field_428 as i32) >= 0 {
        if (field_431 as i8 as u32) <= 3 {
            let global_6 = read_f32(0x8042_CC88);
            let global_7 = read_u32(0x8042_A050);
            let global_8 = read_f32(0x8042_CC8C);
            let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            method_call(global_7, this as u32, field_428, field_431 as i8 as u32, global_6, global_8, field_414, field_41c, field_420);
        } else {
            if (field_431 as i8 as u32) == 0x32 {
                let global_9 = read_f32(platform::rel(0x80B3_24B4usize));
                let global_10 = read_u32(0x8042_A050);
                let global_11 = read_f32(platform::rel(0x80B3_24B8usize));
                let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
                method_call(global_10, this as u32, field_428, field_431 as i8 as u32, global_9, global_11, field_414, field_41c, field_420);
            }
        }
    }
    let global_12 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    let result_9 = call4(0x8019_7F00, global_12, 0x1B4, (stack + 8) as u32, 0);
    result_9
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1BC10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1bc10() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1BC20` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8006cde0_80b1bc20(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_459 = u32::from(read_u8(this + 0x459));
    if field_348 == field_459 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x180) as u16);
    } else {
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_sub(0x180) as u16);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B3_2498usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_4 = method_call(this as u32, (this + 0xAC) as u32, global);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1BD80` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80b1bd80() {
}

/// Calls `0x80B1A860`.
///
/// # Original (untabled)
/// - Address: `0x80B1BD90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b1a860_80b1bd90(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B1_A860usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1BDA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1bda0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1BDB0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1bdb0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1BDC0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1bdc0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1BDD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1bdd0() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1BDE0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80b1bde0(arg3: u32, arg4: u32) {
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

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1BE70` (`d_enemiesNP`), 1228 bytes.
pub unsafe fn step_through_8015f7c0_80b1be70() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_B0F0usize));
    let global_2 = read_u32(platform::rel(0x80B6_B0F4usize));
    let global_3 = read_u32(platform::rel(0x80B6_B0F8usize));
    let global_4 = read_u32(platform::rel(0x80B6_B0FCusize));
    let global_5 = read_u32(platform::rel(0x80B6_B100usize));
    let global_6 = read_u32(platform::rel(0x80B6_B104usize));
    let global_7 = read_u32(platform::rel(0x80B6_B108usize));
    let global_8 = read_u32(platform::rel(0x80B6_B10Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_B110usize));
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
    method_call(platform::rel(0x80B7_9138u32), platform::rel(0x80B6_B1C8u32), platform::rel(0x80B6_B108u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_9138usize), platform::rel(0x80B6_B2CCu32));
    write_u32(platform::rel(0x80B7_9144usize), local_d4);
    write_u32(platform::rel(0x80B7_9148usize), local_d8);
    write_u32(platform::rel(0x80B7_914Cusize), local_dc);
    write_u32(platform::rel(0x80B7_9150usize), local_c8);
    write_u32(platform::rel(0x80B7_9154usize), local_cc);
    write_u32(platform::rel(0x80B7_9158usize), local_d0);
    write_u32(platform::rel(0x80B7_915Cusize), local_bc);
    write_u32(platform::rel(0x80B7_9160usize), local_c0);
    write_u32(platform::rel(0x80B7_9164usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9138u32), platform::rel(0x80B1_C340u32), platform::rel(0x80B7_9128u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B6_B114usize));
    let global_11 = read_u32(platform::rel(0x80B6_B118usize));
    let global_12 = read_u32(platform::rel(0x80B6_B11Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_B120usize));
    let global_14 = read_u32(platform::rel(0x80B6_B124usize));
    let global_15 = read_u32(platform::rel(0x80B6_B128usize));
    let global_16 = read_u32(platform::rel(0x80B6_B12Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_B130usize));
    let global_18 = read_u32(platform::rel(0x80B6_B134usize));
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
    method_call(platform::rel(0x80B7_9178u32), platform::rel(0x80B6_B1E8u32), platform::rel(0x80B6_B12Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_9178usize), platform::rel(0x80B6_B2CCu32));
    write_u32(platform::rel(0x80B7_9184usize), local_b0);
    write_u32(platform::rel(0x80B7_9188usize), local_b4);
    write_u32(platform::rel(0x80B7_918Cusize), local_b8);
    write_u32(platform::rel(0x80B7_9190usize), local_a4);
    write_u32(platform::rel(0x80B7_9194usize), local_a8);
    write_u32(platform::rel(0x80B7_9198usize), local_ac);
    write_u32(platform::rel(0x80B7_919Cusize), local_98);
    write_u32(platform::rel(0x80B7_91A0usize), local_9c);
    write_u32(platform::rel(0x80B7_91A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9178u32), platform::rel(0x80B1_C340u32), platform::rel(0x80B7_9168u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B6_B138usize));
    let global_20 = read_u32(platform::rel(0x80B6_B13Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_B140usize));
    let global_22 = read_u32(platform::rel(0x80B6_B144usize));
    let global_23 = read_u32(platform::rel(0x80B6_B148usize));
    let global_24 = read_u32(platform::rel(0x80B6_B14Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_B150usize));
    let global_26 = read_u32(platform::rel(0x80B6_B154usize));
    let global_27 = read_u32(platform::rel(0x80B6_B158usize));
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
    method_call(platform::rel(0x80B7_91B8u32), platform::rel(0x80B6_B208u32), platform::rel(0x80B6_B150u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_91B8usize), platform::rel(0x80B6_B2CCu32));
    write_u32(platform::rel(0x80B7_91C4usize), local_8c);
    write_u32(platform::rel(0x80B7_91C8usize), local_90);
    write_u32(platform::rel(0x80B7_91CCusize), local_94);
    write_u32(platform::rel(0x80B7_91D0usize), local_80);
    write_u32(platform::rel(0x80B7_91D4usize), local_84);
    write_u32(platform::rel(0x80B7_91D8usize), local_88);
    write_u32(platform::rel(0x80B7_91DCusize), local_74);
    write_u32(platform::rel(0x80B7_91E0usize), local_78);
    write_u32(platform::rel(0x80B7_91E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_91B8u32), platform::rel(0x80B1_C340u32), platform::rel(0x80B7_91A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B6_B15Cusize));
    let global_29 = read_u32(platform::rel(0x80B6_B160usize));
    let global_30 = read_u32(platform::rel(0x80B6_B164usize));
    let global_31 = read_u32(platform::rel(0x80B6_B168usize));
    let global_32 = read_u32(platform::rel(0x80B6_B16Cusize));
    let global_33 = read_u32(platform::rel(0x80B6_B170usize));
    let global_34 = read_u32(platform::rel(0x80B6_B174usize));
    let global_35 = read_u32(platform::rel(0x80B6_B178usize));
    let global_36 = read_u32(platform::rel(0x80B6_B17Cusize));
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
    method_call(platform::rel(0x80B7_91F8u32), platform::rel(0x80B6_B22Cu32), platform::rel(0x80B6_B174u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_91F8usize), platform::rel(0x80B6_B2CCu32));
    write_u32(platform::rel(0x80B7_9204usize), local_68);
    write_u32(platform::rel(0x80B7_9208usize), local_6c);
    write_u32(platform::rel(0x80B7_920Cusize), local_70);
    write_u32(platform::rel(0x80B7_9210usize), local_5c);
    write_u32(platform::rel(0x80B7_9214usize), local_60);
    write_u32(platform::rel(0x80B7_9218usize), local_64);
    write_u32(platform::rel(0x80B7_921Cusize), local_50);
    write_u32(platform::rel(0x80B7_9220usize), local_54);
    write_u32(platform::rel(0x80B7_9224usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_91F8u32), platform::rel(0x80B1_C340u32), platform::rel(0x80B7_91E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B6_B180usize));
    let global_38 = read_u32(platform::rel(0x80B6_B184usize));
    let global_39 = read_u32(platform::rel(0x80B6_B188usize));
    let global_40 = read_u32(platform::rel(0x80B6_B18Cusize));
    let global_41 = read_u32(platform::rel(0x80B6_B190usize));
    let global_42 = read_u32(platform::rel(0x80B6_B194usize));
    let global_43 = read_u32(platform::rel(0x80B6_B198usize));
    let global_44 = read_u32(platform::rel(0x80B6_B19Cusize));
    let global_45 = read_u32(platform::rel(0x80B6_B1A0usize));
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
    method_call(platform::rel(0x80B7_9238u32), platform::rel(0x80B6_B250u32), platform::rel(0x80B6_B198u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_9238usize), platform::rel(0x80B6_B2CCu32));
    write_u32(platform::rel(0x80B7_9244usize), local_44);
    write_u32(platform::rel(0x80B7_9248usize), local_48);
    write_u32(platform::rel(0x80B7_924Cusize), local_4c);
    write_u32(platform::rel(0x80B7_9250usize), local_38);
    write_u32(platform::rel(0x80B7_9254usize), local_3c);
    write_u32(platform::rel(0x80B7_9258usize), local_40);
    write_u32(platform::rel(0x80B7_925Cusize), local_2c);
    write_u32(platform::rel(0x80B7_9260usize), local_30);
    write_u32(platform::rel(0x80B7_9264usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9238u32), platform::rel(0x80B1_C340u32), platform::rel(0x80B7_9228u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B6_B1A4usize));
    let global_47 = read_u32(platform::rel(0x80B6_B1A8usize));
    let global_48 = read_u32(platform::rel(0x80B6_B1ACusize));
    let global_49 = read_u32(platform::rel(0x80B6_B1B0usize));
    let global_50 = read_u32(platform::rel(0x80B6_B1B4usize));
    let global_51 = read_u32(platform::rel(0x80B6_B1B8usize));
    let global_52 = read_u32(platform::rel(0x80B6_B1BCusize));
    let global_53 = read_u32(platform::rel(0x80B6_B1C0usize));
    let global_54 = read_u32(platform::rel(0x80B6_B1C4usize));
    write_u32(stack, global_46);
    write_u32(stack + 4, global_47);
    write_u32(stack + 8, global_48);
    write_u32(stack + 0xC, global_49);
    write_u32(stack + 0x10, global_50);
    write_u32(stack + 0x14, global_51);
    write_u32(stack + 0x18, global_52);
    write_u32(stack + 0x1C, global_53);
    write_u32(stack + 0x20, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_C400usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80B6_B1BCu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B7_9274u32), platform::rel(0x80B6_B274u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_9280usize), local_20);
    write_u32(platform::rel(0x80B7_9284usize), local_24);
    write_u32(platform::rel(0x80B7_9288usize), local_28);
    write_u32(platform::rel(0x80B7_928Cusize), local_14);
    write_u32(platform::rel(0x80B7_9290usize), local_18);
    write_u32(platform::rel(0x80B7_9294usize), local_1c);
    write_u32(platform::rel(0x80B7_9298usize), local_8);
    write_u32(platform::rel(0x80B7_929Cusize), local_c);
    write_u32(platform::rel(0x80B7_92A0usize), local_10);
    write_u32(platform::rel(0x80B7_9274usize), platform::rel(0x80B6_B298u32));
    write_u32(platform::rel(0x80B7_92A4usize), result_11);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B7_9274u32), platform::rel(0x80B1_C3A0u32), platform::rel(0x80B7_9268u32), platform::rel(0x80B6_B298u32), local_c, local_8, local_1c, local_18);
    result_13
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1C410` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b1c4f0_80b1c410(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B1_C4F0usize), field_30);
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
/// - Address: `0x80B1C660` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b1c660(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80B1C740` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80b1c740(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B1C770` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b1c770() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B1C780` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b1c780() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1C790` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1c790() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B1C7A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b1c7a0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1C7B0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80b1c7b0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80B1C810` (`d_enemiesNP`), 352 bytes.
pub unsafe fn create_80b1c810() -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_28C0, 0x6D8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_B5E0u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_B5E0u32));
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
        let global = read_f32(platform::rel(0x80B3_2558usize));
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        write_u32(result.wrapping_add(0x610) as usize, 1);
        write_f32(result.wrapping_add(0x628) as usize, global);
        write_f32(result.wrapping_add(0x62C) as usize, global);
        write_f32(stack, global);
        write_f32(stack + 4, global);
        write_f32(stack + 8, global);
        write_f32(result.wrapping_add(0x630) as usize, global);
        call2(0x8006_9020, result.wrapping_add(0x668), 0x8032_9548);
        write_u32(result.wrapping_add(0x684) as usize, 0);
        write_u32(result.wrapping_add(0x68C) as usize, 0);
        write_u32(result.wrapping_add(0x690) as usize, result);
        write_u32(result.wrapping_add(0x694) as usize, platform::rel(0x80B6_B890u32));
        write_u32(result.wrapping_add(0x698) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x69C) as usize, platform::rel(0x80B6_B8C0u32));
        write_u32(result.wrapping_add(0x6A0) as usize, platform::rel(0x80B6_B8D8u32));
        write_u32(result.wrapping_add(0x6A4) as usize, result.wrapping_add(0x668));
        write_u32(result.wrapping_add(0x6A8) as usize, 0);
        call7(0x8015_FC90, result.wrapping_add(0x6AC), result.wrapping_add(0x698), result.wrapping_add(0x69C), 0x8037_7A04, platform::rel(0x80B6_B8D8u32), platform::rel(0x80B6_B8C0u32), platform::rel(0x80B6_B890u32));
        write_u32(result.wrapping_add(0x694) as usize, platform::rel(0x80B6_B860u32));
    }
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1CAC0` (`d_enemiesNP`), 396 bytes.
pub unsafe fn step_through_80b1cc50_80b1cac0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80B1_CC50usize), this as u32);
    let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x80B3_2640usize));
    let global_2 = read_f32(platform::rel(0x80B3_2558usize));
    let field_7fbd3e60 = u32::from(read_u8((((result_2 & 0xFF) ^ 1).wrapping_sub(0x7FBD_3E60)) as usize));
    let global_3 = read_f32(platform::rel(0x80B3_2644usize));
    write_u32(stack, 0x4330_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_2648usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_2648usize) + 4)));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let field_7f4cda7c = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_2584u32))) as usize) as i16 as u32;
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u8(this + 0x348, result_2 as u8);
    write_u16(this + 0x102, field_7f4cda7c as u16);
    write_f32(this + 0x5F8, fsubs(local_8, global_4));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_255Cu32), platform::rel(0x80B3_2584u32), result_2.rotate_left(1) & 0x1FE, global_2, global, fsubs(local_8, global_4), global_4 as f32);
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0x5EC, 1);
    let result_5 = call1(0x800B_2EE0, 2);
    write_u32(this + 0x604, result_5.wrapping_add(2));
    let result_6 = call1(0x800B_2EE0, 0xFFF);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0x65C, result_6 & 7);
    write_f32(this + 0x64C, field_ac);
    write_f32(this + 0x650, field_b0);
    write_f32(this + 0x654, field_b4);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x484) as u32, 1, 1, 1, field_b0, field_ac);
    write_u8(this + 0x36D, 0);
    write_u32(this + 0x660, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_92B8u32));
    call1(platform::rel(0x80B1_D090usize), this as u32);
    call1(platform::rel(0x80B1_D210usize), this as u32);
    let field_628 = read_f32(this + 0x628);
    let field_62c = read_f32(this + 0x62C);
    let field_630 = read_f32(this + 0x630);
    write_f32(this + 0x634, field_628);
    write_f32(this + 0x638, field_62c);
    write_f32(this + 0x63C, field_630);
    let method_call = platform::guest_fn!(0x800E_8B30, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x668) as u32, 0xF, 2, field_62c, field_628);
    1
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80B1CF10` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_28_80b1cf10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1CF20` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_8006c9f0_80b1cf20(this: usize) -> u32 {
    let result = call1(0x8006_C9F0, this as u32);
    if result != 0 {
        let field_38c = u32::from(read_u8(this + 0x38C));
        let global = u32::from(read_u8(0x8042_9CFB));
        if global & ((1u32.checked_shl(field_38c & 63).unwrap_or(0)) & 0xFF) == 0 {
            let field_120 = read_u32(this + 0x120);
            let chosen: u32;
            if field_120 & 2 != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0x60) as usize;
                let result_2 = call2(method, this as u32, global);
                if result_2 == 0 {
                    return 1;
                }
                chosen = 0;
            } else {
                chosen = 1;
            }
            return chosen;
        }
    }
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1D010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1d010() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B1D020` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b1d020() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1D030` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b1d090_80b1d030(this: usize) -> u32 {
    call1(platform::rel(0x80B1_D090usize), this as u32);
    let field_628 = read_f32(this + 0x628);
    let field_62c = read_f32(this + 0x62C);
    let field_630 = read_f32(this + 0x630);
    write_f32(this + 0x634, field_628);
    write_f32(this + 0x638, field_62c);
    write_f32(this + 0x63C, field_630);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_D210usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, field_62c, field_628);
    let result_3 = call1(0x800E_8C00, (this + 0x668) as u32);
    result_3
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80B1D1E0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80b1d1e0(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls the virtual method in slot `+0x258`.
///
/// # Original (untabled)
/// - Address: `0x80B1D3A0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_slot_258_80b1d3a0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let field_4 = read_u32(arg5 + 4);
    let method = read_u32(object_60 + 0x258) as usize;
    call2(method, this as u32, field_4);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1D3E0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80b1d3e0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1D6E0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80b1dc00_80b1d6e0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2558usize));
    let method_call = platform::guest_fn!(platform::rel(0x80B1_DC00usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B6_B5B8u32), 0, global);
    let global_2 = read_f32(platform::rel(0x80B3_2558usize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x584), global_2);
    call3(platform::rel(0x80B1_DC70usize), arg3, platform::rel(0x80B6_B5B8u32), 0);
    let global_3 = read_f32(platform::rel(0x80B3_2558usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    let result_4 = method_call(arg3.wrapping_add(0x5C0), 0, global_3);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1D760` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_800b8700_80b1d760(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_2684usize));
    let global_2 = read_f32(platform::rel(0x80B3_2688usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B3_268Cusize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B3_2690usize));
    write_u32(stack + 0x20, 0);
    let global_5 = read_f32(platform::rel(0x80B3_2558usize));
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
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x24, fadds(f64::from(global), f64::from(field_b4)));
    write_f32(stack, global_3);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_2558u32), global_4, global_3, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, fadds(f64::from(global), f64::from(field_b4)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1D880` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_virtual_80b1d880(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_7 = read_u32(object_394 + 0x2C) as usize;
    let result = call1(method_7, (this + 0x394) as u32);
    let field_5f0 = read_u32(this + 0x5F0);
    if field_5f0 == 0 {
        let vtable = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_3, result, platform::rel(0x80B7_93B8u32));
        if result_2 == 0 {
            write_u32(this + 0x600, 0);
            let vtable_2 = read_u32(result as usize) as usize;
            let method_5 = read_u32(vtable_2 + 0x14) as usize;
            let result_3 = call2(method_5, result, platform::rel(0x80B7_9338u32));
            if result_3 != 0 {
                write_u32(this + 0x600, 1);
                let object_694 = read_u32(this + 0x694) as usize;
                let method_6 = read_u32(object_694 + 0x18) as usize;
                call2(method_6, (this + 0x694) as u32, 0x8037_1B48);
            }
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let result_5 = call2(method, this as u32, platform::rel(0x80B7_92B8u32));
            return result_5;
        }
    }
    let object_694_2 = read_u32(this + 0x694) as usize;
    let method_4 = read_u32(object_694_2 + 0x18) as usize;
    call2(method_4, (this + 0x694) as u32, 0x8037_1B48);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_7 = call2(method_2, this as u32, platform::rel(0x80B7_93B8u32));
    result_7
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80B1D9A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_18_80b1d9a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1DB00` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_virtual_80b1db00(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xA4) as usize;
    call1(method_2, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x80B3_2694usize));
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global)));
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60_2 + 0x9C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, field_b0);
    let object_60_3 = read_u32(arg4 + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x6C) as usize;
    let result_3 = call1(method_4, arg4 as u32);
    let field_0 = u32::from(read_u8(result_3 as usize));
    let global_2 = read_f32(platform::rel(0x80B3_2650usize));
    let global_3 = read_f32(platform::rel(0x80B3_2640usize));
    write_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x10);
    let field_b0_2 = read_f32(arg4 + 0xB0);
    write_u16(this + 0x100, 0);
    write_f32(this + 0x5FC, fadds(f64::from(global_2), f64::from(field_b0_2)));
    let field_348 = u32::from(read_u8(arg4 + 0x348));
    write_f32(this + 0xDC, global_3);
    let field_7f4cda7c = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_2584u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7f4cda7c as u16);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_4 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_9434u32), platform::rel(0x80B3_2584u32), 0x10, fadds(f64::from(global_2), f64::from(field_b0_2)), global_2);
    1
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80B1DE70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80b1de70(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1DE80` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_800a1830_80b1de80(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    write_u8(this + 0x45A, 1);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1DFD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1dfd0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1E310` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1e310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1E530` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1e530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1EA40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1ea40() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1EC00` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_80b1dc00_80b1ec00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x2C) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_8004);
    let chosen: u32;
    if result_2 == 0 {
        let global = read_f32(platform::rel(0x80B3_2558usize));
        let method_call = platform::guest_fn!(platform::rel(0x80B1_DC00usize), fn(u32, u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B6_B5D4u32), 0, global);
        let global_2 = read_f32(platform::rel(0x80B3_26A0usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, global_2);
        call3(platform::rel(0x80B1_DC70usize), this as u32, platform::rel(0x80B6_B5D4u32), 0);
        let global_3 = read_f32(platform::rel(0x80B3_26A0usize));
        let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
        method_call((this + 0x5C0) as u32, 0, global_3);
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        if (field_102 as i32) >= 0 {
            write_u8(this + 0x348, 0);
        } else {
            write_u8(this + 0x348, 1);
        }
        let field_348 = u32::from(read_u8(this + 0x348));
        let global_4 = read_f32(platform::rel(0x80B3_2558usize));
        let global_5 = read_f32(platform::rel(0x80B3_2694usize));
        let field_7f4cd918 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_26E8u32))) as usize);
        let global_6 = read_f32(platform::rel(0x80B3_26C0usize));
        write_f32(this + 0xE8, field_7f4cd918);
        write_f32(this + 0xEC, global_5);
        write_f32(this + 0xF0, global_4);
        write_f32(this + 0xF4, field_7f4cd918);
        write_f32(this + 0xF8, global_6);
        write_f32(this + 0xFC, global_4);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        let result_7 = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_25F8u32), platform::rel(0x80B3_2608u32), platform::rel(0x80B3_2618u32), global_4, global_5, field_7f4cd918);
        write_u16(this + 0x104, 0);
        write_u32(this + 0x5EC, 0);
        chosen = result_7;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800A82A0`.
///
/// # Original (untabled)
/// - Address: `0x80B1ED30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a82a0_80b1ed30(arg3: u32) -> u32 {
    let result = call1(0x800A_82A0, arg3);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1ED40` (`d_enemiesNP`), 364 bytes.
pub unsafe fn step_through_8006cde0_80b1ed40(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_2 = read_u32(object_5c0 + 0x14) as usize;
    call1(method_2, (this + 0x5C0) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    let chosen: u32;
    if result_5 != 0 {
        let field_274 = read_u32(this + 0x274);
        if field_274 & 0x100 != 0 {
            call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
            let result_7 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
            let chosen_2: u32;
            if result_7 != 0 {
                let field_274_2 = read_u32(this + 0x274);
                let chosen_3: u32;
                if field_274_2 & 0x0040_0000 == 0 {
                    let global = read_f32(platform::rel(0x80B3_2694usize));
                    write_f32(this + 0xEC, global);
                    let global_2 = read_u32(0x8042_9D5C);
                    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                    let result_9 = call4(0x8019_7F00, global_2, 0x1C8, stack as u32, 0);
                    chosen_3 = result_9;
                } else {
                    chosen_3 = result_7;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result_7;
            }
            return chosen_2;
        }
        let global_3 = read_u32(platform::rel(0x80B3_26F0usize));
        write_u32(stack + 8, global_3);
        let global_4 = read_u32(platform::rel(0x80B3_26F4usize));
        let global_5 = read_u32(platform::rel(0x80B3_26F8usize));
        let global_6 = read_u32(platform::rel(0x80B3_26FCusize));
        let global_7 = read_u32(platform::rel(0x80B3_2700usize));
        let global_8 = read_u32(platform::rel(0x80B3_2704usize));
        let global_9 = read_u32(platform::rel(0x80B3_2708usize));
        let global_10 = read_u32(platform::rel(0x80B3_270Cusize));
        write_u32(stack + 0x24, global_10);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u32(stack + 0xC, global_4);
        let local_2d = u32::from(read_u8(stack + 0x25));
        write_u32(stack + 0x10, global_5);
        let local_10 = read_f32(stack + 8);
        write_u32(stack + 0x14, global_6);
        let local_14 = read_f32(stack + 0xC);
        let local_18 = read_f32(stack + 0x10);
        let local_1c = read_f32(stack + 0x14);
        write_u32(stack + 0x18, global_7);
        write_u32(stack + 0x1C, global_8);
        write_u32(stack + 0x20, global_9);
        write_u8(stack + 0x24, field_348 as u8);
        write_u8(this + 0x432, 1);
        write_f32(this + 0x414, local_10);
        write_f32(this + 0x418, local_14);
        write_f32(this + 0x41C, local_18);
        write_f32(this + 0x420, local_1c);
        write_u32(this + 0x424, global_7);
        write_u32(this + 0x428, global_8);
        write_u32(this + 0x42C, global_9);
        write_u8(this + 0x430, field_348 as u8);
        write_u8(this + 0x431, local_2d as u8);
        chosen = 1;
    } else {
        call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
        let result_11 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        let chosen_4: u32;
        if result_11 != 0 {
            let field_274_3 = read_u32(this + 0x274);
            let chosen_5: u32;
            if field_274_3 & 0x0040_0000 == 0 {
                let global_11 = read_f32(platform::rel(0x80B3_2694usize));
                write_f32(this + 0xEC, global_11);
                let global_12 = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                let result_13 = call4(0x8019_7F00, global_12, 0x1C8, stack as u32, 0);
                chosen_5 = result_13;
            } else {
                chosen_5 = result_11;
            }
            chosen_4 = chosen_5;
        } else {
            chosen_4 = result_11;
        }
        chosen = chosen_4;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1EF70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1ef70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B1F030` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b1f030() {
}

/// Reads the field at `+0x610`.
///
/// # Original (untabled)
/// - Address: `0x80B1F040` (`d_enemiesNP`), 8 bytes.
pub unsafe fn get_610_80b1f040(this: usize) -> u32 {
    let field_610 = read_u32(this + 0x610);
    field_610
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1F050` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80097c40_80b1f050(this: usize) -> u32 {
    call1(0x8009_7C40, this as u32);
    let object_694 = read_u32(this + 0x694) as usize;
    let method = read_u32(object_694 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x694) as u32, 0x8037_1C08);
    result_2
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80B1F0A0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80b1f0a0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1F0D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1f0d0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1F0E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1f0e0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B1F0F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b1f0f0() -> u32 {
    0
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1F100` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_800e8d30_80b1f100(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x668) != 0 {
            call1(0x800E_8D30, arg3.wrapping_add(0x668));
            if arg3.wrapping_add(0x694) != 0 {
                if arg3.wrapping_add(0x694) != 0 {
                    if arg3.wrapping_add(0x6AC) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x6AC), 0);
                    }
                }
            }
            call2(0x8006_9060, arg3.wrapping_add(0x668), 0xFFFF_FFFF);
        }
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

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80B1F1D0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_c_80b1f1d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80B1F1E0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_10_80b1f1e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B1F1F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_14_80b1f1f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80B1F200` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80b1f200(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80B1F210` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80b1f210(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80B1F220` (`d_enemiesNP`), 96 bytes.
pub unsafe fn call_slot_c_80b1f220(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80B1F280` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_0_80b1f280(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80B1F290` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_28_80b1f290(this: usize) -> u32 {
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
/// - Address: `0x80B1F2B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80b1f2b0(this: usize) -> u32 {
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
/// - Address: `0x80B1F2D0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_30_80b1f2d0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80B1F2F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_20_80b1f2f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80B1F300` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_24_80b1f300(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1F310` (`d_enemiesNP`), 1620 bytes.
pub unsafe fn step_through_8015f7c0_80b1f310() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_B988usize));
    let global_2 = read_u32(platform::rel(0x80B6_B98Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_B990usize));
    let global_4 = read_u32(platform::rel(0x80B6_B994usize));
    let global_5 = read_u32(platform::rel(0x80B6_B998usize));
    let global_6 = read_u32(platform::rel(0x80B6_B99Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_B9A0usize));
    let global_8 = read_u32(platform::rel(0x80B6_B9A4usize));
    let global_9 = read_u32(platform::rel(0x80B6_B9A8usize));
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
    method_call(platform::rel(0x80B7_92B8u32), platform::rel(0x80B6_BAA8u32), platform::rel(0x80B6_B9A0u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_92B8usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_92C4usize), local_11c);
    write_u32(platform::rel(0x80B7_92C8usize), local_120);
    write_u32(platform::rel(0x80B7_92CCusize), local_124);
    write_u32(platform::rel(0x80B7_92D0usize), local_110);
    write_u32(platform::rel(0x80B7_92D4usize), local_114);
    write_u32(platform::rel(0x80B7_92D8usize), local_118);
    write_u32(platform::rel(0x80B7_92DCusize), local_104);
    write_u32(platform::rel(0x80B7_92E0usize), local_108);
    write_u32(platform::rel(0x80B7_92E4usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_92B8u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_92A8u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B6_B9ACusize));
    let global_11 = read_u32(platform::rel(0x80B6_B9B0usize));
    let global_12 = read_u32(platform::rel(0x80B6_B9B4usize));
    let global_13 = read_u32(platform::rel(0x80B6_B9B8usize));
    let global_14 = read_u32(platform::rel(0x80B6_B9BCusize));
    let global_15 = read_u32(platform::rel(0x80B6_B9C0usize));
    let global_16 = read_u32(platform::rel(0x80B6_B9C4usize));
    let global_17 = read_u32(platform::rel(0x80B6_B9C8usize));
    let global_18 = read_u32(platform::rel(0x80B6_B9CCusize));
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
    method_call(platform::rel(0x80B7_92F8u32), platform::rel(0x80B6_BAC4u32), platform::rel(0x80B6_B9C4u32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_92F8usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_9304usize), local_f8);
    write_u32(platform::rel(0x80B7_9308usize), local_fc);
    write_u32(platform::rel(0x80B7_930Cusize), local_100);
    write_u32(platform::rel(0x80B7_9310usize), local_ec);
    write_u32(platform::rel(0x80B7_9314usize), local_f0);
    write_u32(platform::rel(0x80B7_9318usize), local_f4);
    write_u32(platform::rel(0x80B7_931Cusize), local_e0);
    write_u32(platform::rel(0x80B7_9320usize), local_e4);
    write_u32(platform::rel(0x80B7_9324usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_92F8u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_92E8u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B6_B9D0usize));
    let global_20 = read_u32(platform::rel(0x80B6_B9D4usize));
    let global_21 = read_u32(platform::rel(0x80B6_B9D8usize));
    let global_22 = read_u32(platform::rel(0x80B6_B9DCusize));
    let global_23 = read_u32(platform::rel(0x80B6_B9E0usize));
    let global_24 = read_u32(platform::rel(0x80B6_B9E4usize));
    let global_25 = read_u32(platform::rel(0x80B6_B9E8usize));
    let global_26 = read_u32(platform::rel(0x80B6_B9ECusize));
    let global_27 = read_u32(platform::rel(0x80B6_B9F0usize));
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
    method_call(platform::rel(0x80B7_9338u32), platform::rel(0x80B6_BAE8u32), platform::rel(0x80B6_B9E8u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_9338usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_9344usize), local_d4);
    write_u32(platform::rel(0x80B7_9348usize), local_d8);
    write_u32(platform::rel(0x80B7_934Cusize), local_dc);
    write_u32(platform::rel(0x80B7_9350usize), local_c8);
    write_u32(platform::rel(0x80B7_9354usize), local_cc);
    write_u32(platform::rel(0x80B7_9358usize), local_d0);
    write_u32(platform::rel(0x80B7_935Cusize), local_bc);
    write_u32(platform::rel(0x80B7_9360usize), local_c0);
    write_u32(platform::rel(0x80B7_9364usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9338u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_9328u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B6_B9F4usize));
    let global_29 = read_u32(platform::rel(0x80B6_B9F8usize));
    let global_30 = read_u32(platform::rel(0x80B6_B9FCusize));
    let global_31 = read_u32(platform::rel(0x80B6_BA00usize));
    let global_32 = read_u32(platform::rel(0x80B6_BA04usize));
    let global_33 = read_u32(platform::rel(0x80B6_BA08usize));
    let global_34 = read_u32(platform::rel(0x80B6_BA0Cusize));
    let global_35 = read_u32(platform::rel(0x80B6_BA10usize));
    let global_36 = read_u32(platform::rel(0x80B6_BA14usize));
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
    method_call(platform::rel(0x80B7_9378u32), platform::rel(0x80B6_BB08u32), platform::rel(0x80B6_BA0Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_9378usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_9384usize), local_b0);
    write_u32(platform::rel(0x80B7_9388usize), local_b4);
    write_u32(platform::rel(0x80B7_938Cusize), local_b8);
    write_u32(platform::rel(0x80B7_9390usize), local_a4);
    write_u32(platform::rel(0x80B7_9394usize), local_a8);
    write_u32(platform::rel(0x80B7_9398usize), local_ac);
    write_u32(platform::rel(0x80B7_939Cusize), local_98);
    write_u32(platform::rel(0x80B7_93A0usize), local_9c);
    write_u32(platform::rel(0x80B7_93A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9378u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_9368u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B6_BA18usize));
    let global_38 = read_u32(platform::rel(0x80B6_BA1Cusize));
    let global_39 = read_u32(platform::rel(0x80B6_BA20usize));
    let global_40 = read_u32(platform::rel(0x80B6_BA24usize));
    let global_41 = read_u32(platform::rel(0x80B6_BA28usize));
    let global_42 = read_u32(platform::rel(0x80B6_BA2Cusize));
    let global_43 = read_u32(platform::rel(0x80B6_BA30usize));
    let global_44 = read_u32(platform::rel(0x80B6_BA34usize));
    let global_45 = read_u32(platform::rel(0x80B6_BA38usize));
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
    method_call(platform::rel(0x80B7_93B8u32), platform::rel(0x80B6_BB28u32), platform::rel(0x80B6_BA30u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_93B8usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_93C4usize), local_8c);
    write_u32(platform::rel(0x80B7_93C8usize), local_90);
    write_u32(platform::rel(0x80B7_93CCusize), local_94);
    write_u32(platform::rel(0x80B7_93D0usize), local_80);
    write_u32(platform::rel(0x80B7_93D4usize), local_84);
    write_u32(platform::rel(0x80B7_93D8usize), local_88);
    write_u32(platform::rel(0x80B7_93DCusize), local_74);
    write_u32(platform::rel(0x80B7_93E0usize), local_78);
    write_u32(platform::rel(0x80B7_93E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_93B8u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_93A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B6_BA3Cusize));
    let global_47 = read_u32(platform::rel(0x80B6_BA40usize));
    let global_48 = read_u32(platform::rel(0x80B6_BA44usize));
    let global_49 = read_u32(platform::rel(0x80B6_BA48usize));
    let global_50 = read_u32(platform::rel(0x80B6_BA4Cusize));
    let global_51 = read_u32(platform::rel(0x80B6_BA50usize));
    let global_52 = read_u32(platform::rel(0x80B6_BA54usize));
    let global_53 = read_u32(platform::rel(0x80B6_BA58usize));
    let global_54 = read_u32(platform::rel(0x80B6_BA5Cusize));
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
    method_call(platform::rel(0x80B7_93F8u32), platform::rel(0x80B6_BB48u32), platform::rel(0x80B6_BA54u32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_93F8usize), platform::rel(0x80B6_BBDCu32));
    write_u32(platform::rel(0x80B7_9404usize), local_68);
    write_u32(platform::rel(0x80B7_9408usize), local_6c);
    write_u32(platform::rel(0x80B7_940Cusize), local_70);
    write_u32(platform::rel(0x80B7_9410usize), local_5c);
    write_u32(platform::rel(0x80B7_9414usize), local_60);
    write_u32(platform::rel(0x80B7_9418usize), local_64);
    write_u32(platform::rel(0x80B7_941Cusize), local_50);
    write_u32(platform::rel(0x80B7_9420usize), local_54);
    write_u32(platform::rel(0x80B7_9424usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_93F8u32), platform::rel(0x80B1_F970u32), platform::rel(0x80B7_93E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B6_BA60usize));
    let global_56 = read_u32(platform::rel(0x80B6_BA64usize));
    let global_57 = read_u32(platform::rel(0x80B6_BA68usize));
    let global_58 = read_u32(platform::rel(0x80B6_BA6Cusize));
    let global_59 = read_u32(platform::rel(0x80B6_BA70usize));
    let global_60 = read_u32(platform::rel(0x80B6_BA74usize));
    let global_61 = read_u32(platform::rel(0x80B6_BA78usize));
    let global_62 = read_u32(platform::rel(0x80B6_BA7Cusize));
    let global_63 = read_u32(platform::rel(0x80B6_BA80usize));
    write_u32(stack + 0x24, global_55);
    write_u32(stack + 0x28, global_56);
    write_u32(stack + 0x2C, global_57);
    write_u32(stack + 0x30, global_58);
    write_u32(stack + 0x34, global_59);
    write_u32(stack + 0x38, global_60);
    write_u32(stack + 0x3C, global_61);
    write_u32(stack + 0x40, global_62);
    write_u32(stack + 0x44, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_FA40usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B6_BA78u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80B7_9434u32), platform::rel(0x80B6_BB68u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_9440usize), local_44);
    write_u32(platform::rel(0x80B7_9444usize), local_48);
    write_u32(platform::rel(0x80B7_9448usize), local_4c);
    write_u32(platform::rel(0x80B7_944Cusize), local_38);
    write_u32(platform::rel(0x80B7_9450usize), local_3c);
    write_u32(platform::rel(0x80B7_9454usize), local_40);
    write_u32(platform::rel(0x80B7_9458usize), local_2c);
    write_u32(platform::rel(0x80B7_945Cusize), local_30);
    write_u32(platform::rel(0x80B7_9460usize), local_34);
    write_u32(platform::rel(0x80B7_9434usize), platform::rel(0x80B6_BBA8u32));
    write_u32(platform::rel(0x80B7_9464usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9434u32), platform::rel(0x80B1_F9D0u32), platform::rel(0x80B7_9428u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B6_BA84usize));
    let global_65 = read_u32(platform::rel(0x80B6_BA88usize));
    let global_66 = read_u32(platform::rel(0x80B6_BA8Cusize));
    let global_67 = read_u32(platform::rel(0x80B6_BA90usize));
    let global_68 = read_u32(platform::rel(0x80B6_BA94usize));
    let global_69 = read_u32(platform::rel(0x80B6_BA98usize));
    let global_70 = read_u32(platform::rel(0x80B6_BA9Cusize));
    let global_71 = read_u32(platform::rel(0x80B6_BAA0usize));
    let global_72 = read_u32(platform::rel(0x80B6_BAA4usize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80B1_FA30usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B6_BA9Cu32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_9474u32), platform::rel(0x80B6_BB88u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_9480usize), local_20);
    write_u32(platform::rel(0x80B7_9484usize), local_24);
    write_u32(platform::rel(0x80B7_9488usize), local_28);
    write_u32(platform::rel(0x80B7_948Cusize), local_14);
    write_u32(platform::rel(0x80B7_9490usize), local_18);
    write_u32(platform::rel(0x80B7_9494usize), local_1c);
    write_u32(platform::rel(0x80B7_9498usize), local_8);
    write_u32(platform::rel(0x80B7_949Cusize), local_c);
    write_u32(platform::rel(0x80B7_94A0usize), local_10);
    write_u32(platform::rel(0x80B7_9474usize), platform::rel(0x80B6_BBA8u32));
    write_u32(platform::rel(0x80B7_94A4usize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B7_9474u32), platform::rel(0x80B1_F9D0u32), platform::rel(0x80B7_9468u32), local_c, local_8, local_1c, local_18, local_14);
    result_18
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1FA50` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b1fb30_80b1fa50(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B1_FB30usize), field_30);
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
/// - Address: `0x80B1FCA0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b1fca0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B1FDC0` (`d_enemiesNP`), 368 bytes.
pub unsafe fn step_through_80b1ff30_80b1fdc0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80B1_FF30usize), this as u32);
    let result_2 = call1(platform::rel(0x80B2_0010usize), this as u32);
    let chosen: u32;
    if result_2 == 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        let field_0 = read_u32(result_2 as usize);
        let global = read_f32(platform::rel(0x80B3_2734usize));
        let field_ac = read_f32(this + 0xAC);
        let field_b0 = read_f32(this + 0xB0);
        let field_b0_2 = read_f32(this + 0xB0);
        write_f32(this + 0x55C, field_ac);
        let field_ac_2 = read_f32(this + 0xAC);
        write_f32(this + 0x560, field_b0);
        let global_2 = read_f32(platform::rel(0x80B3_2738usize));
        let global_3 = read_f32(0x8042_BB0C);
        write_u32(this + 0x654, field_0);
        let global_4 = read_f32(platform::rel(0x80B3_2740usize));
        let global_5 = read_f32(0x8042_BB08);
        write_f32(this + 0xB4, global);
        let global_6 = read_f32(platform::rel(0x80B3_2744usize));
        write_f32(this + 0x564, global);
        let global_7 = read_f32(platform::rel(0x80B3_273Cusize));
        write_f32(result_2.wrapping_add(0x61C) as usize, field_ac_2);
        let global_8 = read_f32(platform::rel(0x80B3_2748usize));
        write_f32(result_2.wrapping_add(0x620) as usize, field_b0_2);
        let global_9 = read_f32(platform::rel(0x80B3_274Cusize));
        write_f32(result_2.wrapping_add(0x624) as usize, global_2);
        let global_10 = read_f32(platform::rel(0x80B3_2750usize));
        let global_11 = read_f32(platform::rel(0x80B3_2754usize));
        let global_12 = read_f32(platform::rel(0x80B3_2758usize));
        write_f32(stack + 0x10, field_ac_2);
        let global_13 = read_f32(platform::rel(0x80B3_275Cusize));
        write_f32(stack + 0x14, field_b0_2);
        write_f32(stack + 0x18, global_2);
        write_f32(this + 0xDC, global_7);
        write_f32(this + 0xE0, global_7);
        write_f32(this + 0xE4, global_7);
        write_f32(stack, global_3);
        write_f32(stack + 4, global_3);
        write_f32(stack + 8, fadds(f64::from(global_4), f64::from(global_5)));
        write_f32(stack + 0xC, fadds(f64::from(global_4), f64::from(global_5)));
        write_f32(this + 0x320, global_6);
        write_f32(this + 0x324, global_8);
        write_f32(this + 0x318, global_9);
        write_f32(this + 0x31C, global_10);
        write_f32(this + 0x338, global_3);
        write_f32(this + 0x33C, global_3);
        write_f32(this + 0x340, fadds(f64::from(global_4), f64::from(global_5)));
        write_f32(this + 0x344, fadds(f64::from(global_4), f64::from(global_5)));
        let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x56C) as u32, this as u32, platform::rel(0x80B2_0300u32), 0, 0, 3, 0, 0, global_11, global_12, global_13, global_6, global_9, global_8, fadds(f64::from(global_4), f64::from(global_5)), global_3);
        write_u32(this + 0x63C, 1);
        call1(0x8007_F900, (this + 0x56C) as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_94B8u32));
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B200B0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_80b200b0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x56C) as u32);
    call1(platform::rel(0x80B2_01E0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B20110` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_virtual_80b20110(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    let object_550 = read_u32(this + 0x550) as usize;
    let method_2 = read_u32(object_550 + 0x14) as usize;
    call1(method_2, (this + 0x550) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B20170` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b20170() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B20180` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8007f950_80b20180(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x56C) as u32);
    let field_650 = read_u32(this + 0x650);
    if field_650 == 0 {
        let field_654 = read_u32(this + 0x654);
        let result_2 = call1(0x8016_2D00, field_654);
        if result_2 != 0 {
            call1(0x8016_2510, result_2);
        }
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B204F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b204f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B20500` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b20500() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B20510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b20510() {
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B20520` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_e8_80b20520(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_2744usize));
    let global_2 = read_f32(platform::rel(0x80B3_276Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B20540` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b20540() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B206A0` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80b206a0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_BED8usize));
    let global_2 = read_u32(platform::rel(0x80B6_BEDCusize));
    let global_3 = read_u32(platform::rel(0x80B6_BEE0usize));
    let global_4 = read_u32(platform::rel(0x80B6_BEE4usize));
    let global_5 = read_u32(platform::rel(0x80B6_BEE8usize));
    let global_6 = read_u32(platform::rel(0x80B6_BEECusize));
    let global_7 = read_u32(platform::rel(0x80B6_BEF0usize));
    let global_8 = read_u32(platform::rel(0x80B6_BEF4usize));
    let global_9 = read_u32(platform::rel(0x80B6_BEF8usize));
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
    method_call(platform::rel(0x80B7_94B8u32), platform::rel(0x80B6_BF20u32), platform::rel(0x80B6_BEF0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_94B8usize), platform::rel(0x80B6_BF5Cu32));
    write_u32(platform::rel(0x80B7_94C4usize), local_44);
    write_u32(platform::rel(0x80B7_94C8usize), local_48);
    write_u32(platform::rel(0x80B7_94CCusize), local_4c);
    write_u32(platform::rel(0x80B7_94D0usize), local_38);
    write_u32(platform::rel(0x80B7_94D4usize), local_3c);
    write_u32(platform::rel(0x80B7_94D8usize), local_40);
    write_u32(platform::rel(0x80B7_94DCusize), local_2c);
    write_u32(platform::rel(0x80B7_94E0usize), local_30);
    write_u32(platform::rel(0x80B7_94E4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_94B8u32), platform::rel(0x80B2_0860u32), platform::rel(0x80B7_94A8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B6_BEFCusize));
    let global_11 = read_u32(platform::rel(0x80B6_BF00usize));
    let global_12 = read_u32(platform::rel(0x80B6_BF04usize));
    let global_13 = read_u32(platform::rel(0x80B6_BF08usize));
    let global_14 = read_u32(platform::rel(0x80B6_BF0Cusize));
    let global_15 = read_u32(platform::rel(0x80B6_BF10usize));
    let global_16 = read_u32(platform::rel(0x80B6_BF14usize));
    let global_17 = read_u32(platform::rel(0x80B6_BF18usize));
    let global_18 = read_u32(platform::rel(0x80B6_BF1Cusize));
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
    method_call(platform::rel(0x80B7_94F8u32), platform::rel(0x80B6_BF3Cu32), platform::rel(0x80B6_BF14u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_94F8usize), platform::rel(0x80B6_BF5Cu32));
    write_u32(platform::rel(0x80B7_9504usize), local_20);
    write_u32(platform::rel(0x80B7_9508usize), local_24);
    write_u32(platform::rel(0x80B7_950Cusize), local_28);
    write_u32(platform::rel(0x80B7_9510usize), local_14);
    write_u32(platform::rel(0x80B7_9514usize), local_18);
    write_u32(platform::rel(0x80B7_9518usize), local_1c);
    write_u32(platform::rel(0x80B7_951Cusize), global_10);
    write_u32(platform::rel(0x80B7_9520usize), local_c);
    write_u32(platform::rel(0x80B7_9524usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_94F8u32), platform::rel(0x80B2_0860u32), platform::rel(0x80B7_94E8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B208C0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b208c0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B20950` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b20950(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B20CC0` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_8007fda0_80b20cc0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_750 = read_u32(this + 0x750);
    if field_750 != 0 {
        write_u32(this + 0x750, field_750.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_750);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(0x8002_17B0, this as u32);
    let object_6f8 = read_u32(this + 0x6F8) as usize;
    let method_2 = read_u32(object_6f8 + 0x14) as usize;
    call1(method_2, (this + 0x6F8) as u32);
    let method_call = platform::guest_fn!(0x8016_62E0, fn(u32, u32) -> f32);
    let result_5 = method_call((this + 0x6F8) as u32, 0);
    let global = read_f32(platform::rel(0x80B3_2790usize));
    if global == result_5 {
        let global_2 = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_8C30, global_2, 0x275, stack as u32, 0);
    }
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B3_2794usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let global_4 = read_f32(platform::rel(0x80B3_2798usize));
    write_f32(this + 0x778, field_ac);
    write_f32(this + 0x77C, fadds(f64::from(field_b0), f64::from(global_3)));
    write_f32(this + 0x780, field_b4);
    write_f32(this + 0x784, global_4);
    let object_774 = read_u32(this + 0x774) as usize;
    write_f32(stack + 8, field_ac);
    let method_3 = read_u32(object_774 + 0xC) as usize;
    write_f32(stack + 0x10, field_b4);
    write_f32(stack + 0xC, fadds(f64::from(field_b0), f64::from(global_3)));
    let method_call = platform::guest_fn!(method_3, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x774) as u32, fadds(f64::from(field_b0), f64::from(global_3)), field_b4, field_ac);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B20E30` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b20e30(this: usize) -> u32 {
    let object_6b8 = read_u32(this + 0x6B8) as usize;
    let method = read_u32(object_6b8 + 0x14) as usize;
    call1(method, (this + 0x6B8) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B210B0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn step_through_806b1b10_80b210b0(this: usize, arg4: usize) -> u32 {
    let field_8 = u32::from(read_u16(arg4 + 8));
    if field_8 == 0x15A {
        write_u32(this + 0x60C, 0);
        let result = call1(platform::rel(0x806B_1B10usize), arg4 as u32);
        return result;
    }
    let result_2 = call1(0x8002_0BF0, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B21300` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b21300() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B21310` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80b21310() {
}

/// Calls `0x80B210D0`.
///
/// # Original (untabled)
/// - Address: `0x80B21320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b210d0_80b21320(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B2_10D0usize), arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B21330` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_8016a780_80b21330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x758), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x6F8), 0xFFFF_FFFF);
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
/// - Address: `0x80B21540` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b21540(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B215D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b215d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B216F0` (`d_enemiesNP`), 564 bytes.
pub unsafe fn step_through_80b21bd0_80b216f0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B3_2814usize));
    write_u32(stack, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x80B3_2810usize));
    write_u32(stack + 4, ((field_4 >> 8) & 0xF).wrapping_add(1));
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_2828usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_2828usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_4 = read_f32(platform::rel(0x80B3_2818usize));
    write_u32(this + 0x5EC, field_4 & 0xF);
    write_f32(this + 0xB4, global_2);
    write_u32(this + 0x5F0, (field_4 >> 12) & 0xF);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u32(this + 0x5F4, (field_4 >> 8) & 0xF);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_1BD0usize), fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_4 & 0xF, (field_4 >> 8) & 0xF, field_4, fsubs(local_8, global_3), global_3 as f32, global, global_2);
    let field_5ec = read_u32(this + 0x5EC);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    if field_5ec == 1 {
        let global_5 = read_f32(platform::rel(0x80B3_281Cusize));
        write_f32(this + 0xDC, global_5);
        write_f32(this + 0xE0, global_5);
        write_f32(this + 0xE4, global_5);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_27ECu32));
        let global_6 = read_f32(platform::rel(0x80B3_27BCusize));
        let global_7 = read_f32(platform::rel(0x80B3_27B8usize));
        let global_8 = read_f32(platform::rel(0x80B3_27C4usize));
        let global_9 = read_f32(platform::rel(0x80B3_27C0usize));
        write_f32(this + 0x320, global_7);
        write_f32(this + 0x324, global_6);
        write_f32(this + 0x318, global_9);
        write_f32(this + 0x31C, global_8);
        write_u32(this + 0x5C0, 0);
        write_u32(this + 0x5C4, 0xFFFE_2000);
        write_u32(this + 0x5CC, 0);
        write_u32(this + 0x5D0, 0x0001_E000);
        write_u32(this + 0x5D8, 0x0001_E000);
        write_u32(this + 0x5DC, 0);
        chosen = global_9;
        chosen_2 = global_6;
        chosen_3 = global_7;
    } else {
        let global_10 = read_f32(platform::rel(0x80B3_2820usize));
        write_f32(this + 0xDC, global_10);
        write_f32(this + 0xE0, global_10);
        write_f32(this + 0xE4, global_10);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_27C8u32));
        let global_11 = read_f32(platform::rel(0x80B3_27ACusize));
        let global_12 = read_f32(platform::rel(0x80B3_27A8usize));
        let global_13 = read_f32(platform::rel(0x80B3_27B4usize));
        let global_14 = read_f32(platform::rel(0x80B3_27B0usize));
        write_f32(this + 0x320, global_12);
        write_f32(this + 0x324, global_11);
        write_f32(this + 0x318, global_14);
        write_f32(this + 0x31C, global_13);
        write_u32(this + 0x5C0, 0);
        write_u32(this + 0x5C4, 0xFFFF_2000);
        write_u32(this + 0x5CC, 0);
        write_u32(this + 0x5D0, 0xE000);
        write_u32(this + 0x5D8, 0xE000);
        write_u32(this + 0x5DC, 0);
        chosen = global_14;
        chosen_2 = global_11;
        chosen_3 = global_12;
    }
    write_u32(this + 0x5BC, 0x8000_0000);
    write_u32(this + 0x5C8, 0x8000_0000);
    write_u32(this + 0x5D4, 0x8000_0000);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x5BC) as u32, (this + 0x5C8) as u32, (this + 0x5D4) as u32, chosen, chosen_2, chosen_3);
    let field_5f0 = read_u32(this + 0x5F0);
    if field_5f0 == 0 {
        write_f32(this + 0xEC, (f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32);
    } else {
        if field_5f0 == 1 {
            write_f32(this + 0xEC, -((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32));
        } else {
            if field_5f0 == 2 {
                write_f32(this + 0xE8, -((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32));
            } else {
                write_f32(this + 0xE8, (f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32);
            }
        }
    }
    write_u8(this + 0x36D, 0);
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_9578u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B21930` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b21cf0_80b21930(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80B2_1CF0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B21990` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b21990(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B219C0` (`d_enemiesNP`), 248 bytes.
pub unsafe fn return_1_80b219c0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B219D0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn step_through_80b21a00_80b219d0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c == 1 {
        let result = call2(platform::rel(0x80B2_1A00usize), field_4, object_4 as u32);
        return result;
    }
    if field_38c != 3 {
        return field_4;
    }
    let result_2 = call2(platform::rel(0x80B2_1A80usize), field_4, object_4 as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B21A00` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80b21ac0_80b21a00(this: usize, arg4: u32) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_9578u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let result_3 = call2(platform::rel(0x80B2_1AC0usize), this as u32, arg4);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B21A80` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_80064d10_80b21a80(arg3: u32, arg4: usize) -> u32 {
    let field_8 = u32::from(read_u16(arg4 + 8));
    if field_8 != 0xE3 {
        if field_8 != 0x9F {
            if field_8.wrapping_add(0xFEE4) & 0xFFFF > 1 {
                return arg3;
            }
            let result = call3(0x8006_4D10, arg3, 1, field_8);
            return result;
        }
    }
    let result_2 = call3(platform::rel(0x80B2_1B90usize), arg3, arg4 as u32, field_8);
    result_2
}

/// Writes fixed values, starting at `+0x5F8`.
///
/// # Original (untabled)
/// - Address: `0x80B21DD0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_5f8_80b21dd0(this: usize) {
    write_u32(this + 0x5F8, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B21DE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b21de0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B21F40` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80b21f40() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_C600usize));
    let global_2 = read_u32(platform::rel(0x80B6_C60Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_C604usize));
    let global_4 = read_u32(platform::rel(0x80B6_C608usize));
    let global_5 = read_u32(platform::rel(0x80B6_C610usize));
    let global_6 = read_u32(platform::rel(0x80B6_C614usize));
    let global_7 = read_u32(platform::rel(0x80B6_C618usize));
    let global_8 = read_u32(platform::rel(0x80B6_C61Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_C620usize));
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
    method_call(platform::rel(0x80B7_9578u32), platform::rel(0x80B6_C624u32), platform::rel(0x80B6_C618u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_9578usize), platform::rel(0x80B6_C64Cu32));
    write_u32(platform::rel(0x80B7_9584usize), local_20);
    write_u32(platform::rel(0x80B7_9588usize), local_24);
    write_u32(platform::rel(0x80B7_958Cusize), local_28);
    write_u32(platform::rel(0x80B7_9590usize), local_14);
    write_u32(platform::rel(0x80B7_9594usize), local_18);
    write_u32(platform::rel(0x80B7_9598usize), local_1c);
    write_u32(platform::rel(0x80B7_959Cusize), local_8);
    write_u32(platform::rel(0x80B7_95A0usize), local_c);
    write_u32(platform::rel(0x80B7_95A4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_9578u32), platform::rel(0x80B2_2050u32), platform::rel(0x80B7_9568u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B220B0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b220b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B22140` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b22140(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B22240` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80b222e0_80b22240(this: usize) -> u32 {
    call1(platform::rel(0x80B2_22E0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_285Cusize));
    let global_2 = read_f32(platform::rel(0x80B3_2860usize));
    let global_3 = read_f32(platform::rel(0x80B3_2864usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_2838u32), global_2, global);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_95B8u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B22390` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80b22390(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B223E0` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80064af0_80b223e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_2868usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xB4, global);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x18, field_b0);
    write_f32(stack + 0x1C, global);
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

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B224E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b224e0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B224F0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_80b224f0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B22650` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80b22650(this: usize) {
    let global = read_f32(platform::rel(0x80B3_2860usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B22670` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b22670() {
}

/// Stores 5 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80B226F0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_e8_80b226f0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_2860usize));
    write_f32(this + 0xE8, global);
    let global_2 = read_f32(platform::rel(0x80B3_2870usize));
    write_f32(this + 0xEC, global);
    let pointer = read_u32(0x8042_A100) as usize;
    let field_8c0 = read_f32(pointer + 0x8C0);
    write_f32(this + 0x11C, global_2);
    write_u16(this + 0x550, 0);
    write_f32(this + 0xF4, -field_8c0.abs());
    field_8c0.abs()
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B22740` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b22740() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B227D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b227d0() -> u32 {
    0
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B227E0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_80b227e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80B22860` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80b22860() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_C928usize));
    let global_2 = read_u32(platform::rel(0x80B6_C92Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_C930usize));
    let global_4 = read_u32(platform::rel(0x80B6_C934usize));
    let global_5 = read_u32(platform::rel(0x80B6_C938usize));
    let global_6 = read_u32(platform::rel(0x80B6_C93Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_C940usize));
    let global_8 = read_u32(platform::rel(0x80B6_C944usize));
    let global_9 = read_u32(platform::rel(0x80B6_C948usize));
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
    method_call(platform::rel(0x80B7_95B8u32), platform::rel(0x80B6_C970u32), platform::rel(0x80B6_C940u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_95B8usize), platform::rel(0x80B6_C9B0u32));
    write_u32(platform::rel(0x80B7_95C4usize), local_44);
    write_u32(platform::rel(0x80B7_95C8usize), local_48);
    write_u32(platform::rel(0x80B7_95CCusize), local_4c);
    write_u32(platform::rel(0x80B7_95D0usize), local_38);
    write_u32(platform::rel(0x80B7_95D4usize), local_3c);
    write_u32(platform::rel(0x80B7_95D8usize), local_40);
    write_u32(platform::rel(0x80B7_95DCusize), local_2c);
    write_u32(platform::rel(0x80B7_95E0usize), local_30);
    write_u32(platform::rel(0x80B7_95E4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_95B8u32), platform::rel(0x80B2_2A20u32), platform::rel(0x80B7_95A8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B6_C94Cusize));
    let global_11 = read_u32(platform::rel(0x80B6_C950usize));
    let global_12 = read_u32(platform::rel(0x80B6_C954usize));
    let global_13 = read_u32(platform::rel(0x80B6_C958usize));
    let global_14 = read_u32(platform::rel(0x80B6_C95Cusize));
    let global_15 = read_u32(platform::rel(0x80B6_C960usize));
    let global_16 = read_u32(platform::rel(0x80B6_C964usize));
    let global_17 = read_u32(platform::rel(0x80B6_C968usize));
    let global_18 = read_u32(platform::rel(0x80B6_C96Cusize));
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
    method_call(platform::rel(0x80B7_95F8u32), platform::rel(0x80B6_C990u32), platform::rel(0x80B6_C964u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_95F8usize), platform::rel(0x80B6_C9B0u32));
    write_u32(platform::rel(0x80B7_9604usize), local_20);
    write_u32(platform::rel(0x80B7_9608usize), local_24);
    write_u32(platform::rel(0x80B7_960Cusize), local_28);
    write_u32(platform::rel(0x80B7_9610usize), local_14);
    write_u32(platform::rel(0x80B7_9614usize), local_18);
    write_u32(platform::rel(0x80B7_9618usize), local_1c);
    write_u32(platform::rel(0x80B7_961Cusize), global_10);
    write_u32(platform::rel(0x80B7_9620usize), local_c);
    write_u32(platform::rel(0x80B7_9624usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_95F8u32), platform::rel(0x80B2_2A20u32), platform::rel(0x80B7_95E8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B22A80` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b22a80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B22B10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b22b10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B22C90` (`d_enemiesNP`), 360 bytes.
pub unsafe fn step_through_80b22e00_80b22c90(this: usize) -> u32 {
    call1(platform::rel(0x80B2_2E00usize), this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x80B3_28F0usize));
    let global_2 = read_f32(platform::rel(0x80B3_28E0usize));
    let global_3 = read_f32(platform::rel(0x80B3_28ECusize));
    let global_4 = read_f32(platform::rel(0x80B3_28E4usize));
    let global_5 = read_f32(platform::rel(0x80B3_28E8usize));
    write_f32(this + 0xD0, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xD4, global_4);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_5);
    write_u16(this + 0x102, 0x4000);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call(field_38f, (this + 0x5C0) as u32, field_ac, fsubs(f64::from(field_b0), f64::from(global)), global_3, global_4, global_2);
    let chosen: u32;
    if result_2 == 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        let field_5c0 = read_f32(this + 0x5C0);
        let global_6 = read_f32(platform::rel(0x80B3_28F4usize));
        let global_7 = read_f32(platform::rel(0x80B3_28E0usize));
        let global_8 = read_f32(platform::rel(0x80B3_28F8usize));
        write_u16(this + 0x5BC, 0);
        write_u16(this + 0x5BE, 0);
        write_f32(this + 0xB0, fsubs(f64::from(field_5c0), f64::from(global_6)));
        write_f32(this + 0xE8, global_7);
        write_f32(this + 0xEC, global_7);
        write_f32(this + 0xF0, global_7);
        write_f32(this + 0x11C, global_8);
        let pointer = read_u32(0x8042_A100) as usize;
        let field_8c0 = read_f32(pointer + 0x8C0);
        write_f32(this + 0xF4, -field_8c0.abs());
        let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x484) as u32, 0, 0, 1, pointer as u32, global_7, fsubs(f64::from(field_5c0), f64::from(global_6)));
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_2880u32));
        call1(0x8008_C330, (this + 0x148) as u32);
        let result_7 = call1(platform::rel(0x80B2_3540usize), this as u32);
        write_u32(this + 0x5F0, result_7);
        let global_9 = read_f32(platform::rel(0x80B3_28E0usize));
        let method_call = platform::guest_fn!(platform::rel(0x80B2_3890usize), fn(u32, u32, f32) -> u32);
        method_call(this as u32, 1, global_9);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_9638u32));
        chosen = 1;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B22EF0` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_80b23720_80b22ef0(this: usize) -> u32 {
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_3, result, 0x8035_8004);
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394_2 + 0x28) as usize;
            let result_3 = call1(method_5, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_3 as usize) as usize;
            let method_6 = read_u32(vtable_2 + 0x14) as usize;
            let result_4 = call2(method_6, result_3, platform::rel(0x80B7_9738u32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
                let result_5 = call1(platform::rel(0x80B2_3720usize), this as u32);
                if result_5 != 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60 + 0xD4) as usize;
                    call2(method_2, this as u32, platform::rel(0x80B7_9738u32));
                }
            }
        }
    }
    let object_394_3 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394_3 + 0x10) as usize;
    call1(method_4, (this + 0x394) as u32);
    let field_5e8 = read_u32(this + 0x5E8);
    if field_5e8 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80B23000` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80b23000(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23030` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23030() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B23040` (`d_enemiesNP`), 436 bytes.
pub unsafe fn step_through_80162d00_80b23040(this: usize) -> u32 {
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        let field_5f0 = read_u32(this + 0x5F0);
        let result = call1(0x8016_2D00, field_5f0);
        if result != 0 {
            call1(0x8016_2510, result);
            write_u32(this + 0x5F0, 0);
        }
    }
    1
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B230A0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_80064af0_80b230a0(this: usize) -> u32 {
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
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let global = read_f32(platform::rel(0x80B3_28E0usize));
    let global_2 = read_f32(platform::rel(0x80B3_28E4usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x60) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x60) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80B3_28E0usize));
    let global_4 = read_f32(platform::rel(0x80B3_28FCusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x30) as u32, (this + 0x7C) as u32);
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
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let result_13 = call1(platform::rel(0x80B2_3200usize), this as u32);
    result_13
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B23250` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800964a0_80b23250(arg3: u32, arg4: u32, arg5: u32) -> u32 {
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

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B23310` (`d_enemiesNP`), 88 bytes.
pub unsafe fn call_slot_d4_80b23310(this: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B3_2900usize));
        write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global)));
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        method_call(this as u32, 0x8035_8004, field_b0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B23370` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_800b8700_80b23370(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_2908usize));
    let global_2 = read_f32(platform::rel(0x80B3_2904usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0xC, field_ac);
    let global_3 = read_f32(platform::rel(0x80B3_28E0usize));
    write_u32(stack + 0x1C, 0);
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
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, field_ac);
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
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_2880u32), global, fsubs(f64::from(field_b0), f64::from(global_2)), field_ac, field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Writes fixed values, starting at `+0x5EC`.
///
/// # Original (untabled)
/// - Address: `0x80B23930` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_5ec_80b23930(this: usize) {
    write_u32(this + 0x5EC, 0);
    write_u32(this + 0x5C4, 0xF0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23950` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23950() {
}

/// Writes fixed values, starting at `+0x5E0`.
///
/// # Original (untabled)
/// - Address: `0x80B23A90` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_5e0_80b23a90(this: usize) {
    write_u32(this + 0x5E0, 0x55);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23AA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23aa0() {
}

/// Writes fixed values, starting at `+0x5EC`.
///
/// # Original (untabled)
/// - Address: `0x80B23BB0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_5ec_80b23bb0(this: usize) {
    write_u32(this + 0x5EC, 0);
    write_u32(this + 0x5C8, 0xF0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23BD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23bd0() {
}

/// Writes fixed values, starting at `+0x5E0`.
///
/// # Original (untabled)
/// - Address: `0x80B23D10` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_5e0_80b23d10(this: usize) {
    write_u32(this + 0x5E0, 0x55);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23D20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23d20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B23E70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b23e70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B24040` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b24040() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B24050` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_8006cde0_80b24050(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_4 = read_u32(this + 4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_7f4cd6c0 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_2940u32))) as usize) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x300) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(field_7f4cd6c0) as u16);
    if field_4 & 1 == 0 {
        let result_4 = call4(0x8006_FA40, (this + 0x1EC) as u32, 0, field_102, field_100);
        if result_4 != 0 {
            let field_e8 = read_f32(this + 0xE8);
            let field_348_2 = u32::from(read_u8(this + 0x348));
            write_u8(this + 0x348, (field_348_2 ^ 1) as u8);
            write_f32(this + 0xE8, -field_e8);
        }
    }
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B3_2918usize));
    let field_44 = read_f32(pointer + 0x44);
    let field_3c = read_f32(pointer + 0x3C);
    let field_b0 = read_f32(this + 0xB0);
    if field_b0 < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)) {
        write_f32(this + 0xB0, fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)));
    }
    let field_5f0 = read_u32(this + 0x5F0);
    let method_call = platform::guest_fn!(0x8016_2D00, fn(u32, u32, f32, f32, f32) -> u32);
    let result_5 = method_call(field_5f0, pointer as u32, fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)), fsubs(f64::from(field_3c), f64::from(field_44)), field_3c);
    if result_5 != 0 {
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 != 0 {
            return result_5;
        }
    }
    let result_6 = call2(0x8006_4D10, this as u32, 1);
    result_6
}

/// Calls `0x80B230A0`.
///
/// # Original (untabled)
/// - Address: `0x80B24160` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b230a0_80b24160(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B2_30A0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B24170` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b24170() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80B24180` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80b24180(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_9738u32));
    result
}

/// Calls `0x80B23890`.
///
/// # Original (untabled)
/// - Address: `0x80B241A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80b23890_80b241a0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_28E0usize));
    let method_call = platform::guest_fn!(platform::rel(0x80B2_3890usize), fn(u32, u32, f32) -> u32);
    let result = method_call(arg3, 0, global);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B241B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b241b0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B241C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b241c0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B241D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b241d0() -> u32 {
    0
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B241E0` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_8016d4b0_80b241e0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x728) as u32) != 0 {
            if ((this + 0x728) as u32) != 0 {
                write_u32(this + 0x728, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x728) as u32, 0x8032_9958);
                if ((this + 0x728) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x728) as u32, 0);
                }
            }
        }
        if ((this + 0x600) as u32) != 0 {
            if ((this + 0x600) as u32) != 0 {
                write_u32(this + 0x600, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x600) as u32, 0x8032_9958);
                if ((this + 0x600) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x600) as u32, 0);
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

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B242E0` (`d_enemiesNP`), 1228 bytes.
pub unsafe fn step_through_8015f7c0_80b242e0() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_CD00usize));
    let global_2 = read_u32(platform::rel(0x80B6_CD04usize));
    let global_3 = read_u32(platform::rel(0x80B6_CD08usize));
    let global_4 = read_u32(platform::rel(0x80B6_CD0Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_CD10usize));
    let global_6 = read_u32(platform::rel(0x80B6_CD14usize));
    let global_7 = read_u32(platform::rel(0x80B6_CD18usize));
    let global_8 = read_u32(platform::rel(0x80B6_CD1Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_CD20usize));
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
    method_call(platform::rel(0x80B7_9638u32), platform::rel(0x80B6_CDD8u32), platform::rel(0x80B6_CD18u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_9638usize), platform::rel(0x80B6_CEECu32));
    write_u32(platform::rel(0x80B7_9644usize), local_d4);
    write_u32(platform::rel(0x80B7_9648usize), local_d8);
    write_u32(platform::rel(0x80B7_964Cusize), local_dc);
    write_u32(platform::rel(0x80B7_9650usize), local_c8);
    write_u32(platform::rel(0x80B7_9654usize), local_cc);
    write_u32(platform::rel(0x80B7_9658usize), local_d0);
    write_u32(platform::rel(0x80B7_965Cusize), local_bc);
    write_u32(platform::rel(0x80B7_9660usize), local_c0);
    write_u32(platform::rel(0x80B7_9664usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9638u32), platform::rel(0x80B2_47B0u32), platform::rel(0x80B7_9628u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B6_CD24usize));
    let global_11 = read_u32(platform::rel(0x80B6_CD28usize));
    let global_12 = read_u32(platform::rel(0x80B6_CD2Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_CD30usize));
    let global_14 = read_u32(platform::rel(0x80B6_CD34usize));
    let global_15 = read_u32(platform::rel(0x80B6_CD38usize));
    let global_16 = read_u32(platform::rel(0x80B6_CD3Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_CD40usize));
    let global_18 = read_u32(platform::rel(0x80B6_CD44usize));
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
    method_call(platform::rel(0x80B7_9678u32), platform::rel(0x80B6_CDFCu32), platform::rel(0x80B6_CD3Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_9678usize), platform::rel(0x80B6_CEECu32));
    write_u32(platform::rel(0x80B7_9684usize), local_b0);
    write_u32(platform::rel(0x80B7_9688usize), local_b4);
    write_u32(platform::rel(0x80B7_968Cusize), local_b8);
    write_u32(platform::rel(0x80B7_9690usize), local_a4);
    write_u32(platform::rel(0x80B7_9694usize), local_a8);
    write_u32(platform::rel(0x80B7_9698usize), local_ac);
    write_u32(platform::rel(0x80B7_969Cusize), local_98);
    write_u32(platform::rel(0x80B7_96A0usize), local_9c);
    write_u32(platform::rel(0x80B7_96A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9678u32), platform::rel(0x80B2_47B0u32), platform::rel(0x80B7_9668u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B6_CD48usize));
    let global_20 = read_u32(platform::rel(0x80B6_CD4Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_CD50usize));
    let global_22 = read_u32(platform::rel(0x80B6_CD54usize));
    let global_23 = read_u32(platform::rel(0x80B6_CD58usize));
    let global_24 = read_u32(platform::rel(0x80B6_CD5Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_CD60usize));
    let global_26 = read_u32(platform::rel(0x80B6_CD64usize));
    let global_27 = read_u32(platform::rel(0x80B6_CD68usize));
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
    method_call(platform::rel(0x80B7_96B8u32), platform::rel(0x80B6_CE24u32), platform::rel(0x80B6_CD60u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_96B8usize), platform::rel(0x80B6_CEECu32));
    write_u32(platform::rel(0x80B7_96C4usize), local_8c);
    write_u32(platform::rel(0x80B7_96C8usize), local_90);
    write_u32(platform::rel(0x80B7_96CCusize), local_94);
    write_u32(platform::rel(0x80B7_96D0usize), local_80);
    write_u32(platform::rel(0x80B7_96D4usize), local_84);
    write_u32(platform::rel(0x80B7_96D8usize), local_88);
    write_u32(platform::rel(0x80B7_96DCusize), local_74);
    write_u32(platform::rel(0x80B7_96E0usize), local_78);
    write_u32(platform::rel(0x80B7_96E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_96B8u32), platform::rel(0x80B2_47B0u32), platform::rel(0x80B7_96A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B6_CD6Cusize));
    let global_29 = read_u32(platform::rel(0x80B6_CD70usize));
    let global_30 = read_u32(platform::rel(0x80B6_CD74usize));
    let global_31 = read_u32(platform::rel(0x80B6_CD78usize));
    let global_32 = read_u32(platform::rel(0x80B6_CD7Cusize));
    let global_33 = read_u32(platform::rel(0x80B6_CD80usize));
    let global_34 = read_u32(platform::rel(0x80B6_CD84usize));
    let global_35 = read_u32(platform::rel(0x80B6_CD88usize));
    let global_36 = read_u32(platform::rel(0x80B6_CD8Cusize));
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
    method_call(platform::rel(0x80B7_96F8u32), platform::rel(0x80B6_CE48u32), platform::rel(0x80B6_CD84u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_96F8usize), platform::rel(0x80B6_CEECu32));
    write_u32(platform::rel(0x80B7_9704usize), local_68);
    write_u32(platform::rel(0x80B7_9708usize), local_6c);
    write_u32(platform::rel(0x80B7_970Cusize), local_70);
    write_u32(platform::rel(0x80B7_9710usize), local_5c);
    write_u32(platform::rel(0x80B7_9714usize), local_60);
    write_u32(platform::rel(0x80B7_9718usize), local_64);
    write_u32(platform::rel(0x80B7_971Cusize), local_50);
    write_u32(platform::rel(0x80B7_9720usize), local_54);
    write_u32(platform::rel(0x80B7_9724usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_96F8u32), platform::rel(0x80B2_47B0u32), platform::rel(0x80B7_96E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B6_CD90usize));
    let global_38 = read_u32(platform::rel(0x80B6_CD94usize));
    let global_39 = read_u32(platform::rel(0x80B6_CD98usize));
    let global_40 = read_u32(platform::rel(0x80B6_CD9Cusize));
    let global_41 = read_u32(platform::rel(0x80B6_CDA0usize));
    let global_42 = read_u32(platform::rel(0x80B6_CDA4usize));
    let global_43 = read_u32(platform::rel(0x80B6_CDA8usize));
    let global_44 = read_u32(platform::rel(0x80B6_CDACusize));
    let global_45 = read_u32(platform::rel(0x80B6_CDB0usize));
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
    method_call(platform::rel(0x80B7_9738u32), platform::rel(0x80B6_CE70u32), platform::rel(0x80B6_CDA8u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_9738usize), platform::rel(0x80B6_CEECu32));
    write_u32(platform::rel(0x80B7_9744usize), local_44);
    write_u32(platform::rel(0x80B7_9748usize), local_48);
    write_u32(platform::rel(0x80B7_974Cusize), local_4c);
    write_u32(platform::rel(0x80B7_9750usize), local_38);
    write_u32(platform::rel(0x80B7_9754usize), local_3c);
    write_u32(platform::rel(0x80B7_9758usize), local_40);
    write_u32(platform::rel(0x80B7_975Cusize), local_2c);
    write_u32(platform::rel(0x80B7_9760usize), local_30);
    write_u32(platform::rel(0x80B7_9764usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_9738u32), platform::rel(0x80B2_47B0u32), platform::rel(0x80B7_9728u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B6_CDB4usize));
    let global_47 = read_u32(platform::rel(0x80B6_CDB8usize));
    let global_48 = read_u32(platform::rel(0x80B6_CDBCusize));
    let global_49 = read_u32(platform::rel(0x80B6_CDC0usize));
    let global_50 = read_u32(platform::rel(0x80B6_CDC4usize));
    let global_51 = read_u32(platform::rel(0x80B6_CDC8usize));
    let global_52 = read_u32(platform::rel(0x80B6_CDCCusize));
    let global_53 = read_u32(platform::rel(0x80B6_CDD0usize));
    let global_54 = read_u32(platform::rel(0x80B6_CDD4usize));
    write_u32(stack, global_46);
    write_u32(stack + 4, global_47);
    write_u32(stack + 8, global_48);
    write_u32(stack + 0xC, global_49);
    write_u32(stack + 0x10, global_50);
    write_u32(stack + 0x14, global_51);
    write_u32(stack + 0x18, global_52);
    write_u32(stack + 0x1C, global_53);
    write_u32(stack + 0x20, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_4870usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80B6_CDCCu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B7_9774u32), platform::rel(0x80B6_CE94u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_9780usize), local_20);
    write_u32(platform::rel(0x80B7_9784usize), local_24);
    write_u32(platform::rel(0x80B7_9788usize), local_28);
    write_u32(platform::rel(0x80B7_978Cusize), local_14);
    write_u32(platform::rel(0x80B7_9790usize), local_18);
    write_u32(platform::rel(0x80B7_9794usize), local_1c);
    write_u32(platform::rel(0x80B7_9798usize), local_8);
    write_u32(platform::rel(0x80B7_979Cusize), local_c);
    write_u32(platform::rel(0x80B7_97A0usize), local_10);
    write_u32(platform::rel(0x80B7_9774usize), platform::rel(0x80B6_CEB8u32));
    write_u32(platform::rel(0x80B7_97A4usize), result_11);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B7_9774u32), platform::rel(0x80B2_4810u32), platform::rel(0x80B7_9768u32), platform::rel(0x80B6_CEB8u32), local_c, local_8, local_1c, local_18);
    result_13
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B24880` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b24960_80b24880(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B2_4960usize), field_30);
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
/// - Address: `0x80B24AD0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b24ad0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80B24F90`.
///
/// # Original (untabled)
/// - Address: `0x80B24C20` (`d_enemiesNP`), 216 bytes.
pub unsafe fn call_80b24f90_80b24c20(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_2A18usize));
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(0x8042_BB0C);
    let global_3 = read_f32(0x8042_BB08);
    let global_4 = read_f32(platform::rel(0x80B3_2A1Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_7f4cd620 = read_f32(((field_4.rotate_left(2) & 0xC).wrapping_add(platform::rel(0x80B3_29E0u32))) as usize);
    let field_7f4cd600 = read_u32(((((field_4 >> 1) & 1).wrapping_mul(0xC)).wrapping_add(platform::rel(0x80B3_2A00u32))) as usize);
    let field_b0 = read_f32(this + 0xB0);
    let field_7f4cd610 = read_f32(((field_4.rotate_left(2) & 0xC).wrapping_add(platform::rel(0x80B3_29F0u32))) as usize);
    let field_7f4cd5fc = read_u32(((((field_4 >> 1) & 1).wrapping_mul(0xC)).wrapping_add(platform::rel(0x80B3_2A04u32))) as usize);
    let field_7f4cd5f8 = read_u32(((((field_4 >> 1) & 1).wrapping_mul(0xC)).wrapping_add(platform::rel(0x80B3_2A08u32))) as usize);
    write_f32(stack, global_2);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, fadds(f64::from(global), f64::from(global_3)));
    write_f32(stack + 0xC, fadds(f64::from(global), f64::from(global_3)));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global);
    write_f32(this + 0x31C, global);
    write_f32(this + 0x338, global_2);
    write_f32(this + 0x33C, global_2);
    write_f32(this + 0x340, fadds(f64::from(global), f64::from(global_3)));
    write_f32(this + 0x344, fadds(f64::from(global), f64::from(global_3)));
    write_u32(this + 0x524, field_4 & 3);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_7f4cd620)));
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(field_7f4cd610)));
    write_u32(this + 0x528, field_7f4cd600);
    write_u32(this + 0x52C, field_7f4cd5fc);
    write_u32(this + 0x530, field_7f4cd5f8);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_4F90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, field_7f4cd5fc, field_7f4cd600, (((field_4 >> 1) & 1).wrapping_mul(0xC)).wrapping_add(platform::rel(0x80B3_2A00u32)), platform::rel(0x80B3_29F0u32), platform::rel(0x80B3_29E0u32), field_4.rotate_left(2) & 0xC, field_4 & 3, field_b0, fadds(f64::from(field_ac), f64::from(field_7f4cd620)), field_ac, global_4, fadds(f64::from(global), f64::from(global_3)), global, global_2);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B24D00` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b24ee0_80b24d00(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B2_4EE0usize), arg3);
    if result != 0 {
        call1(platform::rel(0x80B2_5020usize), arg3);
        call1(platform::rel(0x80B2_4D90usize), arg3);
    }
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B24D60` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b24d60() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B24D70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b24d70() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B24D80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b24d80() -> u32 {
    1
}

/// Calls a member function through its pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Address: `0x80B251C0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn run_member_80b251c0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let field_538 = read_u32(object_4 + 0x538);
    let chosen: u32;
    if field_538 == 0 {
        let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
        let chosen_2: u32;
        if field_38c == 1 {
            let (member, receiver) =
                ptmf_scall_target(object_4, Descriptor::new(object_4 + 0x528));
            let result = call2(member, receiver as u32, object_4_2 as u32);
            chosen_2 = result;
        } else {
            let chosen_3: u32;
            if field_38c == 3 {
                let field_524 = read_u32(object_4 + 0x524);
                let chosen_4: u32;
                if field_524 == 0 {
                    let field_8 = u32::from(read_u16(object_4_2 + 8));
                    let chosen_5: u32;
                    if field_8 == 0x11C {
                        let field_ac = read_f32(object_4_2 + 0xAC);
                        let field_ac_2 = read_f32(object_4 + 0xAC);
                        let global = read_f32(platform::rel(0x80B3_2A7Cusize));
                        let chosen_6: u32;
                        if (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs() < global {
                            let method_call = platform::guest_fn!(0x8007_0CB0, fn(u32, f32, f32) -> u32);
                            let result_2 = method_call((object_4_2 + 0x1EC) as u32, (fsubs(f64::from(field_ac), f64::from(field_ac_2))).abs(), field_ac);
                            if result_2 != 0 {
                                let field_0 = read_u32(object_4_2);
                                write_u32(object_4 + 0x538, field_0);
                            }
                            chosen_6 = result_2;
                        } else {
                            chosen_6 = platform::rel(0x80B3_0000u32);
                        }
                        chosen_5 = chosen_6;
                    } else {
                        chosen_5 = this as u32;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = this as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = this as u32;
            }
            chosen_2 = chosen_3;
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
/// - Address: `0x80B25520` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b25520() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B25530` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_8016d4b0_80b25530(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x53C) as u32) != 0 {
            write_u32(this + 0x53C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x53C) as u32, 0x8032_9958);
            if ((this + 0x53C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x53C) as u32, 0);
            }
        }
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80B255D0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn create_80b255d0() -> u32 {
    let result = call1(0x8016_28C0, 0x758);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_D218u32));
        call2(0x8006_9020, result.wrapping_add(0x698), platform::rel(0x80B6_D218u32));
        write_u32(result.wrapping_add(0x6B4) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x6B8));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B25660` (`d_enemiesNP`), 300 bytes.
pub unsafe fn step_through_80b25960_80b25660(this: usize) -> u32 {
    let field_38f = u32::from(read_u8(this + 0x38F));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(this + 0x740, field_4 & 0xF);
    write_f32(this + 0x720, field_ac);
    write_f32(this + 0x724, field_b0);
    write_f32(this + 0x728, field_b4);
    if field_38f == 0 {
        let global = read_f32(platform::rel(0x80B3_2A94usize));
        write_f32(this + 0xB4, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B3_2A98usize));
        write_f32(this + 0xB4, global_2);
    }
    write_u8(this + 0x739, 0xFF);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_5960usize), fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_4, field_b0, field_ac);
    let global_3 = read_f32(platform::rel(0x80B3_2A9Cusize));
    let global_4 = read_f32(platform::rel(0x80B3_2AA0usize));
    let global_5 = read_f32(platform::rel(0x80B3_2AA4usize));
    let global_6 = read_f32(platform::rel(0x80B3_2AA8usize));
    let global_7 = read_f32(platform::rel(0x80B3_2A94usize));
    write_f32(this + 0xDC, global_3);
    let field_38f_2 = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_f32(this + 0x714, global_3);
    write_f32(this + 0x718, global_3);
    write_f32(this + 0x71C, global_3);
    write_f32(this + 0x6F8, global_4);
    write_f32(this + 0x6FC, global_5);
    write_f32(this + 0x700, global_6);
    write_f32(this + 0x704, global_7);
    write_u32(this + 0x708, platform::rel(0x80B2_5CA0u32));
    write_u32(this + 0x70C, platform::rel(0x80B2_5D10u32));
    write_u32(this + 0x710, 0);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x6F8) as u32, 3, field_38f_2, (this + 0x714) as u32, platform::rel(0x80B2_5D10u32), platform::rel(0x80B2_5CA0u32), global_6, global_5, global_4, global_3);
    call1(0x8007_F900, (this + 0x534) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_982Cu32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B25790` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_8007fda0_80b25790(this: usize) -> u32 {
    let field_73c = read_u32(this + 0x73C);
    if field_73c != 0 {
        write_u32(this + 0x73C, field_73c.wrapping_sub(1));
    }
    let field_754 = read_u32(this + 0x754);
    if field_754 != 0 {
        write_u32(this + 0x754, field_754.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_754);
    let field_734 = u32::from(read_u8(this + 0x734));
    write_u8(this + 0x72C, 0);
    write_u8(this + 0x72D, 0);
    write_u8(this + 0x72E, 0);
    write_u8(this + 0x731, 0);
    write_u8(this + 0x739, 0xFF);
    write_u8(this + 0x735, field_734 as u8);
    write_u8(this + 0x734, 0);
    call3(0x8007_FDA0, (this + 0x534) as u32, 0xFFFF_FFFF, 0);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Writes fixed values, starting at `+0x689`.
///
/// # Original (untabled)
/// - Address: `0x80B26730` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_689_80b26730(this: usize) {
    write_u8(this + 0x689, 2);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B26740` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b26740() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B26750` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80b264c0_80b26750(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    let field_14 = read_u32(pointer + 0x14);
    let chosen: u32;
    if field_14 == 0 {
        let field_754 = read_u32(this + 0x754);
        if field_754 != 0 {
            call2(platform::rel(0x80B2_64C0usize), this as u32, pointer as u32);
        }
        let result_2 = call1(platform::rel(0x80B2_5D90usize), this as u32);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80B267B0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_ec_80b267b0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B3_2BBCusize));
    let global_2 = read_f32(platform::rel(0x80B3_2BC0usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x634, global_2);
    write_u8(this + 0x689, 0);
    global
}

/// Writes fixed values, starting at `+0x689`.
///
/// # Original (untabled)
/// - Address: `0x80B267E0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_689_80b267e0(this: usize) {
    write_u8(this + 0x689, 2);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B267F0` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_8006cd40_80b267f0(this: usize, arg4: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2A94usize));
    let field_ec = read_f32(this + 0xEC);
    let field_634 = read_f32(this + 0x634);
    write_f32(this + 0xEC, fsubs(f64::from(field_ec), f64::from(field_634)));
    let chosen: u32;
    if fsubs(f64::from(field_ec), f64::from(field_634)) < global {
        write_u8(this + 0x67F, 0);
        write_u8(this + 0x38D, 0xFF);
        chosen = 0;
    } else {
        chosen = arg4;
    }
    let field_ec_2 = read_f32(this + 0xEC);
    let global_2 = read_f32(platform::rel(0x80B3_2BC4usize));
    if field_ec_2 <= global_2 {
        let global_3 = read_f32(platform::rel(0x80B3_2BBCusize));
        write_f32(this + 0xEC, global_3);
    }
    let method_call = platform::guest_fn!(0x8006_CD40, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, chosen, platform::rel(0x80B3_2A88u32), field_ec_2, field_ec);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2EC) as usize;
    let result_2 = call1(method, this as u32);
    result_2
}

/// Calls `0x80B25DE0`.
///
/// # Original (untabled)
/// - Address: `0x80B26890` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_80b25de0_80b26890(this: usize) -> u32 {
    call1(platform::rel(0x80B2_5DE0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_2BC4usize));
    let global_2 = read_f32(platform::rel(0x80B3_2BC0usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x634, global_2);
    write_u8(this + 0x689, 1);
    platform::rel(0x80B3_0000u32)
}

/// Writes fixed values, starting at `+0x689`.
///
/// # Original (untabled)
/// - Address: `0x80B268E0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_689_80b268e0(this: usize) {
    write_u8(this + 0x689, 2);
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B268F0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_8006cd40_80b268f0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_2BBCusize));
    let field_ec = read_f32(this + 0xEC);
    let field_634 = read_f32(this + 0x634);
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(field_634)));
    if fadds(f64::from(field_ec), f64::from(field_634)) >= global {
        write_f32(this + 0xEC, global);
    }
    let method_call = platform::guest_fn!(0x8006_CD40, fn(u32, f32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(field_ec), f64::from(field_634)), field_ec);
    call1(platform::rel(0x80B2_65C0usize), this as u32);
    call1(platform::rel(0x80B2_5E20usize), this as u32);
    call1(platform::rel(0x80B2_60D0usize), this as u32);
    call1(platform::rel(0x80B2_64C0usize), this as u32);
    let field_737 = u32::from(read_u8(this + 0x737));
    if field_737 == 0 {
        let field_ec_2 = read_f32(this + 0xEC);
        let global_2 = read_f32(platform::rel(0x80B3_2A94usize));
        if field_ec_2 >= global_2 {
            write_u8(this + 0x737, 1);
        }
    }
    let field_737_2 = u32::from(read_u8(this + 0x737));
    if field_737_2 == 1 {
        call1(platform::rel(0x80B2_6280usize), this as u32);
        write_u8(this + 0x737, 2);
    } else {
        if field_737_2 == 2 {
            call2(platform::rel(0x80B2_63E0usize), this as u32, 0);
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2F0) as usize;
    let result_8 = call1(method, this as u32);
    result_8
}

/// Writes fixed values, starting at `+0x750`.
///
/// # Original (untabled)
/// - Address: `0x80B269E0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_750_80b269e0(this: usize) {
    write_u32(this + 0x750, 1);
    write_u32(this + 0x754, 8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B26A00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b26a00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B26AC0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_80169d20_80b26ac0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B26B50` (`d_enemiesNP`), 884 bytes.
pub unsafe fn step_through_80b25650_80b26b50() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_D518usize));
    let global_2 = read_u32(platform::rel(0x80B6_D51Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_D520usize));
    let global_4 = read_u32(platform::rel(0x80B6_D524usize));
    let global_5 = read_u32(platform::rel(0x80B6_D528usize));
    let global_6 = read_u32(platform::rel(0x80B6_D52Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_D530usize));
    let global_8 = read_u32(platform::rel(0x80B6_D534usize));
    let global_9 = read_u32(platform::rel(0x80B6_D538usize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_5650usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B6_D530u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_982Cu32), platform::rel(0x80B6_D5A8u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_9838usize), local_8c);
    write_u32(platform::rel(0x80B7_983Cusize), local_90);
    write_u32(platform::rel(0x80B7_9840usize), local_94);
    write_u32(platform::rel(0x80B7_9844usize), local_80);
    write_u32(platform::rel(0x80B7_9848usize), local_84);
    write_u32(platform::rel(0x80B7_984Cusize), local_88);
    write_u32(platform::rel(0x80B7_9850usize), local_74);
    write_u32(platform::rel(0x80B7_9854usize), local_78);
    write_u32(platform::rel(0x80B7_9858usize), local_7c);
    write_u32(platform::rel(0x80B7_982Cusize), platform::rel(0x80B6_D634u32));
    write_u32(platform::rel(0x80B7_985Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_982Cu32), platform::rel(0x80B2_6F30u32), platform::rel(0x80B7_9820u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B6_D53Cusize));
    let global_11 = read_u32(platform::rel(0x80B6_D540usize));
    let global_12 = read_u32(platform::rel(0x80B6_D544usize));
    let global_13 = read_u32(platform::rel(0x80B6_D548usize));
    let global_14 = read_u32(platform::rel(0x80B6_D54Cusize));
    let global_15 = read_u32(platform::rel(0x80B6_D550usize));
    let global_16 = read_u32(platform::rel(0x80B6_D554usize));
    let global_17 = read_u32(platform::rel(0x80B6_D558usize));
    let global_18 = read_u32(platform::rel(0x80B6_D55Cusize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_6FA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B6_D554u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_986Cu32), platform::rel(0x80B6_D5C8u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_9878usize), local_68);
    write_u32(platform::rel(0x80B7_987Cusize), local_6c);
    write_u32(platform::rel(0x80B7_9880usize), local_70);
    write_u32(platform::rel(0x80B7_9884usize), local_5c);
    write_u32(platform::rel(0x80B7_9888usize), local_60);
    write_u32(platform::rel(0x80B7_988Cusize), local_64);
    write_u32(platform::rel(0x80B7_9890usize), local_50);
    write_u32(platform::rel(0x80B7_9894usize), local_54);
    write_u32(platform::rel(0x80B7_9898usize), local_58);
    write_u32(platform::rel(0x80B7_986Cusize), platform::rel(0x80B6_D634u32));
    write_u32(platform::rel(0x80B7_989Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_986Cu32), platform::rel(0x80B2_6F30u32), platform::rel(0x80B7_9860u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B6_D560usize));
    let global_20 = read_u32(platform::rel(0x80B6_D564usize));
    let global_21 = read_u32(platform::rel(0x80B6_D568usize));
    let global_22 = read_u32(platform::rel(0x80B6_D56Cusize));
    let global_23 = read_u32(platform::rel(0x80B6_D570usize));
    let global_24 = read_u32(platform::rel(0x80B6_D574usize));
    let global_25 = read_u32(platform::rel(0x80B6_D578usize));
    let global_26 = read_u32(platform::rel(0x80B6_D57Cusize));
    let global_27 = read_u32(platform::rel(0x80B6_D580usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_6F90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B6_D578u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_98ACu32), platform::rel(0x80B6_D5ECu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_98B8usize), local_44);
    write_u32(platform::rel(0x80B7_98BCusize), local_48);
    write_u32(platform::rel(0x80B7_98C0usize), local_4c);
    write_u32(platform::rel(0x80B7_98C4usize), local_38);
    write_u32(platform::rel(0x80B7_98C8usize), local_3c);
    write_u32(platform::rel(0x80B7_98CCusize), local_40);
    write_u32(platform::rel(0x80B7_98D0usize), local_2c);
    write_u32(platform::rel(0x80B7_98D4usize), local_30);
    write_u32(platform::rel(0x80B7_98D8usize), local_34);
    write_u32(platform::rel(0x80B7_98ACusize), platform::rel(0x80B6_D634u32));
    write_u32(platform::rel(0x80B7_98DCusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_98ACu32), platform::rel(0x80B2_6F30u32), platform::rel(0x80B7_98A0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B6_D584usize));
    let global_29 = read_u32(platform::rel(0x80B6_D588usize));
    let global_30 = read_u32(platform::rel(0x80B6_D58Cusize));
    let global_31 = read_u32(platform::rel(0x80B6_D590usize));
    let global_32 = read_u32(platform::rel(0x80B6_D594usize));
    let global_33 = read_u32(platform::rel(0x80B6_D598usize));
    let global_34 = read_u32(platform::rel(0x80B6_D59Cusize));
    let global_35 = read_u32(platform::rel(0x80B6_D5A0usize));
    let global_36 = read_u32(platform::rel(0x80B6_D5A4usize));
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
    method_call(platform::rel(0x80B7_98F0u32), platform::rel(0x80B6_D610u32), platform::rel(0x80B6_D59Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_98F0usize), platform::rel(0x80B6_D668u32));
    write_u32(platform::rel(0x80B7_98FCusize), local_20);
    write_u32(platform::rel(0x80B7_9900usize), local_24);
    write_u32(platform::rel(0x80B7_9904usize), local_28);
    write_u32(platform::rel(0x80B7_9908usize), local_14);
    write_u32(platform::rel(0x80B7_990Cusize), local_18);
    write_u32(platform::rel(0x80B7_9910usize), local_1c);
    write_u32(platform::rel(0x80B7_9914usize), local_8);
    write_u32(platform::rel(0x80B7_9918usize), local_c);
    write_u32(platform::rel(0x80B7_991Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80B7_98F0u32), platform::rel(0x80B2_6ED0u32), platform::rel(0x80B7_98E0u32), local_c, local_8, local_1c, local_18, local_14);
    result_11
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B26FB0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80b27090_80b26fb0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80B2_7090usize), field_30);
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
/// - Address: `0x80B27200` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b27200(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80B27370` (`d_enemiesNP`), 220 bytes.
pub unsafe fn create_80b27370() -> u32 {
    let result = call1(0x8016_28C0, 0x8D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_D6E8u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_D6E8u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x584) as usize, 0x8031_5BF8);
        write_u32(result.wrapping_add(0x588) as usize, result.wrapping_add(0x584));
        call1(0x8006_9020, result.wrapping_add(0x58C));
        write_u32(result.wrapping_add(0x5A8) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x5AC));
        call5(0x802D_C9A0, result.wrapping_add(0x5F8), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 8);
        call5(0x802D_C9A0, result.wrapping_add(0x658), platform::rel(0x80A2_FC50u32), platform::rel(0x80A0_0200u32), 0xC, 6);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B27450` (`d_enemiesNP`), 364 bytes.
pub unsafe fn step_through_80b27c10_80b27450(this: usize, arg4: u32, _value1: f32, value2: f32) -> u32 {
    let field_8 = u32::from(read_u16(this + 8));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x72C, field_ac);
    write_f32(this + 0x730, field_b0);
    write_f32(this + 0x734, field_b4);
    let chosen: u32;
    let chosen_2: f32;
    let chosen_3: f32;
    let chosen_4: f32;
    if field_8 == 0xA9 {
        let global = read_f32(platform::rel(0x80B3_2C24usize));
        let global_2 = read_f32(platform::rel(0x80B3_2C28usize));
        let global_3 = read_f32(platform::rel(0x80B3_2C2Cusize));
        let global_4 = read_f32(0x8042_BB08);
        write_u32(this + 0x8AC, 1);
        write_f32(this + 0x72C, fsubs(f64::from(field_ac), f64::from(global)));
        write_f32(this + 0x730, fadds(f64::from(field_b0), f64::from(global_2)));
        write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_4)));
        write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_4)));
        chosen = 0x8043_0000;
        chosen_2 = global_3;
        chosen_3 = fadds(f64::from(field_b0), f64::from(global_2));
        chosen_4 = fsubs(f64::from(field_ac), f64::from(global));
    } else {
        let global_5 = read_f32(platform::rel(0x80B3_2C30usize));
        write_u32(this + 0x8AC, 0);
        write_f32(this + 0x72C, fsubs(f64::from(field_ac), f64::from(global_5)));
        write_f32(this + 0x730, fadds(f64::from(field_b0), f64::from(global_5)));
        chosen = arg4;
        chosen_2 = fsubs(f64::from(field_ac), f64::from(global_5));
        chosen_3 = value2;
        chosen_4 = field_ac;
    }
    let field_8ac = read_u32(this + 0x8AC);
    if field_8ac == 0 {
        let method_call = platform::guest_fn!(platform::rel(0x80B2_7C10usize), fn(u32, u32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, chosen, chosen_2, chosen_3, chosen_4, field_b0);
    } else {
        let method_call = platform::guest_fn!(0x800B_BF10, fn(u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x584) as u32, 0, chosen_2, chosen_3, chosen_4, field_b0);
        call4(0x8008_C440, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_2C00u32), 3);
    }
    let global_6 = read_f32(platform::rel(0x80B3_2C34usize));
    let global_7 = read_f32(platform::rel(0x80B3_2C38usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_6);
    write_f32(this + 0xE0, global_6);
    write_f32(this + 0xE4, global_6);
    write_f32(this + 0xB4, global_7);
    write_u8(this + 0x8C8, 0xFF);
    write_u8(this + 0x8C4, 0);
    write_u8(this + 0x8C9, 0xFF);
    write_u8(this + 0x8C5, 0);
    write_u8(this + 0x8CA, 0xFF);
    write_u8(this + 0x8C6, 0);
    write_u8(this + 0x8CB, 0xFF);
    write_u8(this + 0x8C7, 0);
    write_u16(this + 0x8BA, 0);
    write_u16(this + 0x8B6, 0);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, f32) -> u32);
    method_call((this + 0x148) as u32, 0, global_6);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_9930u32));
    let global_8 = read_f32(platform::rel(0x80B3_2C38usize));
    write_f32(this + 0x320, global_8);
    write_f32(this + 0x324, global_8);
    1
}

/// Calls `0x80095240`.
///
/// # Original (untabled)
/// - Address: `0x80B275C0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_80095240_80b275c0(this: usize) -> u32 {
    let result = call1(0x8009_5240, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        write_u16(this + 0x8B6, 0);
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B27610` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_800bbe10_80b27610(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_8ac = read_u32(this + 0x8AC);
    if field_8ac == 1 {
        call1(0x800B_BE10, (this + 0x584) as u32);
        call2(0x800B_BF70, (this + 0x584) as u32, (this + 0xAC) as u32);
    }
    call2(0x8006_4F50, this as u32, 0);
    write_u8(this + 0x8C8, 0xFF);
    write_u8(this + 0x8C9, 0xFF);
    write_u8(this + 0x8CA, 0xFF);
    write_u8(this + 0x8CB, 0xFF);
    write_u32(this + 0x6A4, 0);
    write_u32(this + 0x6A8, 0);
    write_u32(this + 0x6AC, 0);
    write_u32(this + 0x6B0, 0);
    write_u32(this + 0x6B4, 0);
    write_u32(this + 0x6B8, 0);
    write_u32(this + 0x6BC, 0);
    write_u32(this + 0x6C0, 0);
    write_u32(this + 0x6C4, 0);
    write_u32(this + 0x6C8, 0);
    write_u32(this + 0x6CC, 0);
    write_u32(this + 0x6D0, 0);
    write_u32(this + 0x6D4, 0);
    write_u32(this + 0x6D8, 0);
    write_u32(this + 0x6DC, 0);
    write_u32(this + 0x6E0, 0);
    write_u32(this + 0x6E4, 0);
    write_u16(this + 0x8B6, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B276E0` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_801c0bd0_80b276e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8ac = read_u32(this + 0x8AC);
    if field_8ac == 0 {
        let field_ac = read_f32(this + 0xAC);
        let field_b0 = read_f32(this + 0xB0);
        let field_b4 = read_f32(this + 0xB4);
        write_f32(stack + 0xC, field_ac);
        write_f32(stack + 0x10, field_b0);
        write_f32(stack + 0x14, field_b4);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
        let field_100 = u32::from(read_u16(this + 0x100));
        write_u16(stack + 8, field_100 as u16);
        call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 8) as u32);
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
    } else {
        call1(0x800B_C010, (this + 0x584) as u32);
    }
    1
}

/// Calls `0x800BC020`.
///
/// # Original (untabled)
/// - Address: `0x80B277C0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_800bc020_80b277c0(this: usize) -> u32 {
    let field_8ac = read_u32(this + 0x8AC);
    if field_8ac == 1 {
        call1(0x800B_C020, (this + 0x584) as u32);
    }
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B27800` (`d_enemiesNP`), 376 bytes.
pub unsafe fn step_through_8008c590_80b27800(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call2(0x8008_C590, this as u32, (object_4 + 0x148) as u32);
        if result == 0 {
            return result;
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x6C) as usize;
        let result_2 = call1(method, object_4 as u32);
        let field_0 = u32::from(read_u8(result_2 as usize));
        write_u8((((object_4_2 as u32).wrapping_add(field_0 as i8 as u32)).wrapping_add(0x8C8)) as usize, field_0 as u8);
        let field_8ba = u32::from(read_u16(object_4_2 + 0x8BA));
        if field_8ba != 0 {
            return (object_4_2 as u32).wrapping_add(field_0 as i8 as u32);
        }
        let result_3 = call2(0x8013_3640, object_4 as u32, field_0);
        if result_3 == 0 {
            return result_3;
        }
        let field_1035 = u32::from(read_u8(object_4 + 0x1035));
        let field_ac = read_f32(object_4 + 0xAC);
        let field_ac_2 = read_f32(object_4_2 + 0xAC);
        if field_1035 == 2 {
            let global = read_f32(platform::rel(0x80B3_2C38usize));
            if fsubs(f64::from(field_ac), f64::from(field_ac_2)) >= global {
                write_u16(object_4_2 + 0x8B8, 1);
                write_u16(object_4_2 + 0x8BA, 1);
                let method_call = platform::guest_fn!(0x8004_4AC0, fn(u32, f32) -> u32);
                let result_4 = method_call(1, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
                return result_4;
            }
            write_u16(object_4_2 + 0x8B8, 0);
        } else {
            let global_2 = read_f32(platform::rel(0x80B3_2C38usize));
            if fsubs(f64::from(field_ac), f64::from(field_ac_2)) >= global_2 {
                write_u16(object_4_2 + 0x8B8, 0);
            } else {
                write_u16(object_4_2 + 0x8B8, 1);
            }
        }
        write_u16(object_4_2 + 0x8BA, 1);
        let method_call = platform::guest_fn!(0x8004_4AC0, fn(u32, f32) -> u32);
        let result_5 = method_call(1, fsubs(f64::from(field_ac), f64::from(field_ac_2)));
        chosen = result_5;
    } else {
        let chosen_2: u32;
        if field_38c == 3 {
            let result_6 = call1(0x8008_C590, this as u32);
            let chosen_3: u32;
            if result_6 != 0 {
                let field_8 = u32::from(read_u16(object_4 + 8));
                if field_8 != 0x8D {
                    if field_8.wrapping_add(0xFF56) & 0xFFFF > 1 {
                        return field_8.wrapping_add(0x0001_0000);
                    }
                }
                let field_8b6 = u32::from(read_u16(object_4_2 + 0x8B6));
                let field_0_2 = read_u32(object_4);
                write_u32((((object_4_2 as u32).wrapping_add(field_8b6 << 2)).wrapping_add(0x6A4)) as usize, field_0_2);
                let field_8b6_2 = u32::from(read_u16(object_4_2 + 0x8B6));
                write_u16(object_4_2 + 0x8B6, field_8b6_2.wrapping_add(1) as u16);
                if field_8b6_2.wrapping_add(1) & 0xFFFF >= 0x11 {
                    write_u16(object_4_2 + 0x8B6, 0);
                }
                chosen_3 = field_8b6_2;
            } else {
                chosen_3 = result_6;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B27C00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b27c00() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x8BA`.
///
/// # Original (untabled)
/// - Address: `0x80B28370` (`d_enemiesNP`), 28 bytes.
pub unsafe fn reset_8ba_80b28370(this: usize) {
    write_u16(this + 0x8BA, 0);
    write_u8(this + 0x8C4, 0);
    write_u8(this + 0x8C5, 0);
    write_u8(this + 0x8C6, 0);
    write_u8(this + 0x8C7, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B28390` (`d_enemiesNP`), 20 bytes.
pub unsafe fn do_nothing_80b28390() {
}

/// Calls `0x80B27A30`.
///
/// # Original (untabled)
/// - Address: `0x80B283A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80b27a30_80b283a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80B2_7A30usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B28470` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b28470() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B28A00` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b28a00(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B28A90` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b28a90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B28BA0` (`d_enemiesNP`), 680 bytes.
pub unsafe fn step_through_80b292d0_80b28ba0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x730, (field_4 >> 4) & 0xF);
    write_u32(this + 0x72C, field_4 & 0xF);
    write_u32(this + 0x734, (field_4 >> 8) & 0xF);
    write_u32(this + 0x738, field_4 >> 28);
    if field_4 >> 28 == 1 {
        let global = read_f32(platform::rel(0x80B3_2CD8usize));
        write_f32(this + 0xB4, global);
    }
    let field_734 = read_u32(this + 0x734);
    if field_734 == 0 {
        call4(platform::rel(0x80B2_92D0usize), this as u32, (field_4 >> 8) & 0xF, field_4 & 0xF, (field_4 >> 4) & 0xF);
    } else {
        call4(platform::rel(0x80B2_9390usize), this as u32, (field_4 >> 8) & 0xF, field_4 & 0xF, (field_4 >> 4) & 0xF);
    }
    let field_730 = read_u32(this + 0x730);
    let global_2 = read_f32(platform::rel(0x80B3_2CE0usize));
    let field_734_2 = read_u32(this + 0x734);
    let global_3 = read_f32(platform::rel(0x80B3_2CDCusize));
    let field_7f4cd368 = read_f32(((field_730 << 2).wrapping_add(platform::rel(0x80B3_2C98u32))) as usize);
    let field_7f4cd358 = read_f32(((field_730 << 2).wrapping_add(platform::rel(0x80B3_2CA8u32))) as usize);
    let global_4 = read_f32(platform::rel(0x80B3_2CE4usize));
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global_2);
    if field_734_2 == 0 {
        let global_5 = read_f32(platform::rel(0x80B3_2CE8usize));
        write_f32(this + 0x114, global_5);
    } else {
        let global_6 = read_f32(platform::rel(0x80B3_2CECusize));
        write_f32(this + 0x114, global_6);
    }
    let global_7 = read_f32(platform::rel(0x80B3_2CF0usize));
    let field_734_3 = read_u32(this + 0x734);
    let global_8 = read_f32(platform::rel(0x80B3_2CF4usize));
    let global_9 = read_f32(platform::rel(0x80B3_2CF8usize));
    let global_10 = read_f32(platform::rel(0x80B3_2CFCusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_11 = read_f32(platform::rel(0x80B3_2CDCusize));
    write_f32(this + 0xDC, global_7);
    write_f32(this + 0xE0, global_7);
    write_f32(this + 0xE4, global_7);
    write_f32(this + 0x700, global_7);
    write_f32(this + 0x6F8, fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)));
    write_f32(this + 0x6FC, fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)));
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_8) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)))) as f32)));
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from((f64::from(global_9) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32)));
    write_f32(this + 0x720, (f64::from(global_11) * f64::from((f64::from(global_10) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32)) as f32);
    if field_734_3 == 0 {
        let field_38f = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x534) as u32, this as u32, platform::rel(0x80B6_DA44u32), 3, field_38f, (this + 0x6F8) as u32, (f64::from(global_10) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32, fadds(f64::from(field_b0), f64::from((f64::from(global_9) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32)), (f64::from(global_9) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32, fadds(f64::from(field_ac), f64::from((f64::from(global_8) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)))) as f32)), (f64::from(global_8) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)))) as f32, fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)), fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)), global_7);
        write_u32(this + 0x604, 0xE0);
    } else {
        let field_38f_2 = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x534) as u32, this as u32, platform::rel(0x80B6_DA60u32), 3, field_38f_2, (this + 0x6F8) as u32, (f64::from(global_10) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32, fadds(f64::from(field_b0), f64::from((f64::from(global_9) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32)), (f64::from(global_9) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)))) as f32, fadds(f64::from(field_ac), f64::from((f64::from(global_8) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)))) as f32)), (f64::from(global_8) * f64::from(fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)))) as f32, fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd368)) as f32)), fadds(f64::from(global_7), f64::from((f64::from(global_3) * f64::from(field_7f4cd358)) as f32)), global_7);
    }
    call1(0x8007_F900, (this + 0x534) as u32);
    let global_12 = read_f32(platform::rel(0x80B3_2D00usize));
    let field_6f8 = read_f32(this + 0x6F8);
    write_u32(this + 0x710, 0x8000_00C1);
    write_u32(this + 0x71C, 0);
    write_u32(stack + 0xC, fctiwz((f64::from(global_12) * f64::from(field_6f8)) as f32));
    write_u32(stack + 4, fctiwz(-((f64::from(global_12) * f64::from(field_6f8)) as f32)));
    let local_14 = read_u32(stack + 0xC);
    let local_c = read_u32(stack + 4);
    write_u32(this + 0x718, local_14 << 12);
    write_u32(this + 0x714, local_c << 12);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x710) as u32, 0, 0, local_c, 0.0, (f64::from(global_12) * f64::from(field_6f8)) as f32);
    let field_b0_2 = read_f32(this + 0xB0);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, f32) -> u32);
    method_call(this as u32, field_b0_2);
    let field_738 = read_u32(this + 0x738);
    let global_13 = read_f32(platform::rel(0x80B3_2CE0usize));
    write_f32(this + 0xD0, global_13);
    write_f32(this + 0xD4, global_13);
    write_f32(this + 0xD8, global_13);
    if field_738 == 1 {
        let global_14 = read_f32(platform::rel(0x80B3_2CB8usize));
        let global_15 = read_f32(platform::rel(0x80B3_2CBCusize));
        let global_16 = read_f32(platform::rel(0x80B3_2CC4usize));
        let global_17 = read_f32(platform::rel(0x80B3_2CC0usize));
        write_f32(this + 0x320, global_14);
        write_f32(this + 0x324, global_15);
        write_f32(this + 0x318, global_17);
        write_f32(this + 0x31C, global_16);
    } else {
        let field_734_4 = read_u32(this + 0x734);
        if field_734_4 == 0 {
            let global_18 = read_f32(platform::rel(0x80B3_2CC8usize));
            let global_19 = read_f32(platform::rel(0x80B3_2CCCusize));
            let global_20 = read_f32(platform::rel(0x80B3_2CD4usize));
            let global_21 = read_f32(platform::rel(0x80B3_2CD0usize));
            write_f32(this + 0x320, global_18);
            write_f32(this + 0x324, global_19);
            write_f32(this + 0x318, global_21);
            write_f32(this + 0x31C, global_20);
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_99B0u32));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B28E50` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_8007fda0_80b28e50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x534) as u32);
    write_u8(this + 0x73E, 0);
    call1(platform::rel(0x80B2_8F90usize), this as u32);
    call1(0x8002_17B0, this as u32);
    let field_734 = read_u32(this + 0x734);
    if field_734 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    } else {
        let field_738 = read_u32(this + 0x738);
        if field_738 == 0 {
            let result_6 = call2(0x8006_4F50, this as u32, 2);
            if result_6 != 0 {
                write_u8(this + 0x390, 1);
                call2(0x8006_4D10, this as u32, 1);
                if 0 != 0 {
                    call2(0x8006_4F50, this as u32, 0);
                }
                return 1;
            }
        }
        if 1 != 0 {
            call2(0x8006_4F50, this as u32, 0);
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B29140` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_80070cb0_80b29140(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call1(0x8007_0CB0, (arg4 + 0x1EC) as u32);
        let chosen_2: u32;
        if result != 0 {
            let field_ec = read_f32(this + 0xEC);
            let global = read_f32(platform::rel(0x80B3_2CE0usize));
            let chosen_3: u32;
            if field_ec < global {
                let object_60 = read_u32(arg4 + 0x60) as usize;
                let method = read_u32(object_60 + 0x3F8) as usize;
                let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
                let result_2 = method_call(arg4 as u32, this as u32, 0xB, field_ec);
                chosen_3 = result_2;
            } else {
                chosen_3 = platform::rel(0x80B3_0000u32);
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = result;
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
/// - Address: `0x80B29230` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_80b29100_80b29230(arg3: u32, arg4: u32) -> u32 {
    call1(platform::rel(0x80B2_9100usize), arg3);
    let result_2 = call2(0x8002_0BF0, arg3, arg4);
    result_2
}

/// Calls `0x800210F0`.
///
/// # Original (untabled)
/// - Address: `0x80B292C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800210f0_80b292c0(arg3: u32) -> u32 {
    let result = call1(0x8002_10F0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B29990` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b29990() {
}

/// Calls `0x80064610`.
///
/// # Original (untabled)
/// - Address: `0x80B29A10` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80064610_80b29a10(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(0x8006_4610, 0x21B, ((arg4 << 4) | 0x1000_0000) | (arg5 << 8), arg3, 0, 0);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80B29A40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80b29a40() -> u32 {
    0
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B29A50` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_80169d20_80b29a50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80B29AE0` (`d_enemiesNP`), 356 bytes.
pub unsafe fn step_through_8015f7c0_80b29ae0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_DE88usize));
    let global_2 = read_u32(platform::rel(0x80B6_DE8Cusize));
    let global_3 = read_u32(platform::rel(0x80B6_DE90usize));
    let global_4 = read_u32(platform::rel(0x80B6_DE94usize));
    let global_5 = read_u32(platform::rel(0x80B6_DE98usize));
    let global_6 = read_u32(platform::rel(0x80B6_DE9Cusize));
    let global_7 = read_u32(platform::rel(0x80B6_DEA0usize));
    let global_8 = read_u32(platform::rel(0x80B6_DEA4usize));
    let global_9 = read_u32(platform::rel(0x80B6_DEA8usize));
    write_u32(stack + 0x20, global);
    write_u32(stack + 0x24, global_2);
    write_u32(stack + 0x28, global_3);
    write_u32(stack + 0x2C, global_4);
    write_u32(stack + 0x30, global_5);
    write_u32(stack + 0x34, global_6);
    write_u32(stack + 0x38, global_7);
    write_u32(stack + 0x3C, global_8);
    write_u32(stack + 0x40, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_99B0u32), platform::rel(0x80B6_DEACu32), platform::rel(0x80B6_DEA0u32), global_8, global_7, global_6, global_5, global_4);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    write_u32(platform::rel(0x80B7_99B0usize), platform::rel(0x80B6_DEC8u32));
    write_u32(platform::rel(0x80B7_99BCusize), local_40);
    write_u32(platform::rel(0x80B7_99C0usize), local_44);
    write_u32(platform::rel(0x80B7_99C4usize), local_48);
    write_u32(platform::rel(0x80B7_99C8usize), local_34);
    write_u32(platform::rel(0x80B7_99CCusize), local_38);
    write_u32(platform::rel(0x80B7_99D0usize), local_3c);
    write_u32(platform::rel(0x80B7_99D4usize), local_28);
    write_u32(platform::rel(0x80B7_99D8usize), local_2c);
    write_u32(platform::rel(0x80B7_99DCusize), local_30);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_99B0u32), platform::rel(0x80B2_9C50u32), platform::rel(0x80B7_99A0u32), local_2c, local_28, local_3c, local_38, local_34);
    let global_10 = read_f32(platform::rel(0x80B3_2D8Cusize));
    let global_11 = read_f32(platform::rel(0x80B3_2CFCusize));
    let global_12 = read_f32(platform::rel(0x80B3_2CF4usize));
    let global_13 = read_f32(platform::rel(0x80B3_2CE0usize));
    write_f32(platform::rel(0x80B6_DA44usize), global_10);
    write_f32(platform::rel(0x80B6_DA48usize), global_11);
    write_f32(platform::rel(0x80B6_DA4Cusize), global_12);
    write_f32(platform::rel(0x80B6_DA50usize), global_13);
    write_f32(platform::rel(0x80B6_DA60usize), global_10);
    write_f32(platform::rel(0x80B6_DA64usize), global_11);
    write_f32(platform::rel(0x80B6_DA68usize), global_12);
    write_f32(platform::rel(0x80B6_DA6Cusize), global_13);
    write_f32(stack + 0x18, global_10);
    write_f32(stack + 0x1C, global_11);
    write_f32(stack + 0x10, global_12);
    write_f32(stack + 0x14, global_13);
    write_f32(stack + 8, global_10);
    write_f32(stack + 0xC, global_11);
    write_f32(stack, global_12);
    write_f32(stack + 4, global_13);
    platform::rel(0x80B6_DA60u32)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B29CB0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80b29cb0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80B29D40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80b29d40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B29E40` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80b29ee0_80b29e40(this: usize) -> u32 {
    call1(platform::rel(0x80B2_9EE0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B3_2DA0usize));
    let global_2 = read_f32(platform::rel(0x80B3_2DA4usize));
    let global_3 = read_f32(platform::rel(0x80B3_2DA8usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(0x8042_BB0C);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x104, (field_4.rotate_left(13) & 0xE000) as u16);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_2);
    write_f32(this + 0x328, global_4);
    write_f32(this + 0x32C, global_5);
    let method_call = platform::guest_fn!(platform::rel(0x80B2_A070usize), fn(u32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_4, global_3, global_2, global);
    1
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x80B29F90` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_80b29f90(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B29FC0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8016a0f0_80b29fc0(this: usize) -> u32 {
    call3(0x8016_A0F0, (this + 0x544) as u32, 2, 1);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80B2A010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80b2a010() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B2A020` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8016a5d0_80b2a020(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B2A150` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_80b2a150(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80B2A1D0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn create_80b2a1d0() -> u32 {
    let result = call1(0x8016_28C0, 0x530);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_E1B8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B2A220` (`d_enemiesNP`), 320 bytes.
pub unsafe fn step_through_8005ffb0_80b2a220(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_2DB8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_2DB8usize) + 4)));
    let global_2 = read_f32(platform::rel(0x80B3_2DB0usize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    write_u32(stack + 0x24, field_4 & 0xFF);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(stack + 0x20, 0x4330_0000);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    write_u32(stack + 0x2C, (field_4 >> 8) & 0xFF);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(stack + 0x28, 0x4330_0000);
    let local_30 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
    write_f32(this + 0x524, fsubs(local_28, global));
    write_u8(this + 0x52C, ((field_4 >> 24) & 3) as u8);
    write_f32(this + 0x528, fsubs(local_30, global));
    write_u8(this + 0x52D, ((field_4 >> 28) & 7) as u8);
    write_u8(this + 0x52E, (field_4 >> 31) as u8);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fadds(f64::from(field_ac), f64::from((f64::from(global_2) * f64::from(fsubs(local_28, global))) as f32)));
    write_f32(stack + 0x14, fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(fsubs(local_30, global))) as f32)));
    write_f32(stack + 0x18, field_b0);
    write_u8(stack + 0x1C, ((field_4 >> 24) & 3) as u8);
    write_u8(stack + 0x1D, ((field_4 >> 28) & 7) as u8);
    if (field_4 >> 28) & 7 == 4 {
        write_u8(stack + 0x1D, 0xF);
    }
    let field_52e = u32::from(read_u8(this + 0x52E));
    write_u8(stack + 0x1E, field_52e as u8);
    let method_call = platform::guest_fn!(0x8005_FFB0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x80B3_0000u32), (field_4 >> 28) & 7, (field_4 >> 24) & 3, (field_4 >> 8) & 0xFF, 0x4330_0000, 0x8043_0000, field_4, fadds(f64::from(field_ac), f64::from((f64::from(global_2) * f64::from(fsubs(local_28, global))) as f32)), global_2, fsubs(local_30, global), fsubs(local_28, global), field_b4, field_b0, field_ac);
    if result.wrapping_sub(1).leading_zeros() >> 5 == 0 {
        let field_120c = u32::from(read_u8(pointer + 0x120C));
        if field_120c == 1 {
            let field_120d = u32::from(read_u8(pointer + 0x120D));
            if field_120d == 4 {
                let field_120e = u32::from(read_u8(pointer + 0x120E));
                if field_120e == 0 {
                    return 1;
                }
            }
        }
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let global_3 = read_u32(0x8042_9DD0);
    call3(0x8007_E060, global_3, (stack + 0xC) as u32, field_349);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80B2A4B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80b2a4b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80B2A4C0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80b2a4c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}
